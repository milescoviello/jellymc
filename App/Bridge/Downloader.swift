import Foundation
import Synchronization

final class URLSessionDownloader: NSObject, DownloaderBridge {
    static let shared = URLSessionDownloader()

    @MainActor static var backgroundCompletion: (() -> Void)?

    private struct State {
        var session: URLSession?
        var tasks: [String: URLSessionDownloadTask] = [:]
        var sink: DownloadSink?
    }

    private let state = Mutex(State())

    override private init() {
        super.init()
        let configuration = URLSessionConfiguration.background(withIdentifier: "com.milescoviello.jellymc.downloads")
        configuration.sessionSendsLaunchEvents = true
        configuration.isDiscretionary = false
        configuration.timeoutIntervalForRequest = 120
        configuration.timeoutIntervalForResource = 60 * 60 * 12
        let session = URLSession(configuration: configuration, delegate: Relay(self), delegateQueue: nil)
        state.withLock { $0.session = session }
    }

    func attach(sink: DownloadSink) {
        state.withLock { $0.sink = sink }
    }

    func start(id: String, url: String) {
        guard let url = URL(string: url) else {
            finished(id, staged: nil, error: "Could not build the download address.")
            return
        }
        state.withLock { state in
            guard let task = state.session?.downloadTask(with: url) else { return }
            task.taskDescription = id
            state.tasks[id] = task
            task.resume()
        }
    }

    func cancel(id: String) {
        state.withLock { state in
            state.tasks[id]?.cancel()
            state.tasks[id] = nil
        }
    }

    func runningIds() -> [String] {
        guard let session = state.withLock({ $0.session }) else { return [] }
        let found = Mutex<[URLSessionTask]>([])
        let done = DispatchSemaphore(value: 0)
        session.getAllTasks { tasks in
            found.withLock { $0 = tasks }
            done.signal()
        }
        done.wait()
        let running = found.withLock { tasks in
            tasks.compactMap { task -> (String, URLSessionDownloadTask)? in
                guard let task = task as? URLSessionDownloadTask, task.state == .running || task.state == .suspended,
                      let id = task.taskDescription else { return nil }
                return (id, task)
            }
        }
        state.withLock { state in
            for (id, task) in running { state.tasks[id] = task }
        }
        return running.map(\.0)
    }

    fileprivate func progressed(_ id: String, written: Int64, expected: Int64) {
        let fraction = expected > 0 ? Double(written) / Double(expected) : 0
        state.withLock { $0.sink }?.progressed(id: id, fraction: fraction, bytes: written)
    }

    fileprivate func finished(_ id: String, staged: URL?, error: String?) {
        let sink = state.withLock { state in
            state.tasks[id] = nil
            return state.sink
        }
        sink?.finished(id: id, stagedPath: staged?.path, error: error)
    }

    private final class Relay: NSObject, URLSessionDownloadDelegate, Sendable {
        private weak let owner: URLSessionDownloader?

        init(_ owner: URLSessionDownloader) {
            self.owner = owner
        }

        func urlSession(_ session: URLSession, downloadTask: URLSessionDownloadTask, didWriteData _: Int64, totalBytesWritten: Int64, totalBytesExpectedToWrite: Int64) {
            guard let id = downloadTask.taskDescription else { return }
            owner?.progressed(id, written: totalBytesWritten, expected: totalBytesExpectedToWrite)
        }

        func urlSession(_ session: URLSession, downloadTask: URLSessionDownloadTask, didFinishDownloadingTo location: URL) {
            guard let id = downloadTask.taskDescription else { return }
            let status = (downloadTask.response as? HTTPURLResponse)?.statusCode ?? 0
            guard (200 ..< 300).contains(status) else {
                owner?.finished(id, staged: nil, error: "The server answered \(status) to the download.")
                return
            }
            let staged = FileManager.default.temporaryDirectory.appendingPathComponent("jellymc-\(id)-\(UUID().uuidString)")
            do {
                try FileManager.default.moveItem(at: location, to: staged)
                owner?.finished(id, staged: staged, error: nil)
            } catch {
                owner?.finished(id, staged: nil, error: error.localizedDescription)
            }
        }

        func urlSessionDidFinishEvents(forBackgroundURLSession session: URLSession) {
            Task { @MainActor in
                URLSessionDownloader.backgroundCompletion?()
                URLSessionDownloader.backgroundCompletion = nil
            }
        }

        func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
            guard let error, let id = task.taskDescription else { return }
            if (error as NSError).code == NSURLErrorCancelled { return }
            owner?.finished(id, staged: nil, error: error.localizedDescription)
        }
    }
}
