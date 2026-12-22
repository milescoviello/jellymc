
import Foundation

#if canImport(jellymc_ffiFFI)
import jellymc_ffiFFI
#endif

fileprivate extension RustBuffer {
    init(bytes: [UInt8]) {
        let rbuf = bytes.withUnsafeBufferPointer { ptr in
            RustBuffer.from(ptr)
        }
        self.init(capacity: rbuf.capacity, len: rbuf.len, data: rbuf.data)
    }

    static func empty() -> RustBuffer {
        RustBuffer(capacity: 0, len:0, data: nil)
    }

    static func from(_ ptr: UnsafeBufferPointer<UInt8>) -> RustBuffer {
        try! rustCall { ffi_jellymc_ffi_rustbuffer_from_bytes(ForeignBytes(bufferPointer: ptr), $0) }
    }

    func deallocate() {
        try! rustCall { ffi_jellymc_ffi_rustbuffer_free(self, $0) }
    }
}

fileprivate extension ForeignBytes {
    init(bufferPointer: UnsafeBufferPointer<UInt8>) {
        self.init(len: Int32(bufferPointer.count), data: bufferPointer.baseAddress)
    }

    init(rawBufferPointer: UnsafeRawBufferPointer) {
        self.init(
            len: Int32(rawBufferPointer.count),
            data: rawBufferPointer.baseAddress?.assumingMemoryBound(to: UInt8.self)
        )
    }

    init(mutableRawBufferPointer: UnsafeMutableRawBufferPointer) {
        self.init(
            len: Int32(mutableRawBufferPointer.count),
            data: mutableRawBufferPointer.baseAddress?.assumingMemoryBound(to: UInt8.self)
        )
    }
}

fileprivate enum FfiConverterByRefBytes: FfiConverter {
    typealias SwiftType = Data
    typealias FfiType = ForeignBytes

    static func lower<R>(_ value: Data, _ body: (ForeignBytes) throws -> R) rethrows -> R {
        return try value.withUnsafeBytes { rawBuf in
            try body(ForeignBytes(rawBufferPointer: rawBuf))
        }
    }

    static func lower(_ value: Data) -> ForeignBytes {
        fatalError("ByRef bytes cannot use the plain lower: returning ForeignBytes escapes the Data.withUnsafeBytes scope. Use the scope-bound lower(_:_body:) overload instead.")
    }

    static func lift(_ value: ForeignBytes) throws -> Data {
        fatalError("ByRef bytes cannot be lifted: zero-copy &[u8] only flows foreign->Rust")
    }

    static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Data {
        fatalError("ByRef bytes cannot be read from a buffer: zero-copy &[u8] is only supported in argument position, not nested in records/options/etc.")
    }

    static func write(_ value: Data, into buf: inout [UInt8]) {
        fatalError("ByRef bytes cannot be written to a buffer: zero-copy &[u8] is only supported in argument position, not nested in records/options/etc.")
    }
}

fileprivate enum FfiConverterByMutRefBytes {
    static func lower<R>(_ value: inout Data, _ body: (ForeignBytes) throws -> R) rethrows -> R {
        return try value.withUnsafeMutableBytes { rawBuf in
            try body(ForeignBytes(mutableRawBufferPointer: rawBuf))
        }
    }
}



fileprivate extension Data {
    init(rustBuffer: RustBuffer) {
        self.init(
            bytesNoCopy: rustBuffer.data!,
            count: Int(rustBuffer.len),
            deallocator: .none
        )
    }
}


fileprivate func createReader(data: Data) -> (data: Data, offset: Data.Index) {
    (data: data, offset: 0)
}

fileprivate func readInt<T: FixedWidthInteger>(_ reader: inout (data: Data, offset: Data.Index)) throws -> T {
    let range = reader.offset..<reader.offset + MemoryLayout<T>.size
    guard reader.data.count >= range.upperBound else {
        throw UniffiInternalError.bufferOverflow
    }
    if T.self == UInt8.self {
        let value = reader.data[reader.offset]
        reader.offset += 1
        return value as! T
    }
    var value: T = 0
    let _ = withUnsafeMutableBytes(of: &value, { reader.data.copyBytes(to: $0, from: range)})
    reader.offset = range.upperBound
    return value.bigEndian
}

fileprivate func readBytes(_ reader: inout (data: Data, offset: Data.Index), count: Int) throws -> Array<UInt8> {
    let range = reader.offset..<(reader.offset+count)
    guard reader.data.count >= range.upperBound else {
        throw UniffiInternalError.bufferOverflow
    }
    var value = [UInt8](repeating: 0, count: count)
    value.withUnsafeMutableBufferPointer({ buffer in
        reader.data.copyBytes(to: buffer, from: range)
    })
    reader.offset = range.upperBound
    return value
}

fileprivate func readFloat(_ reader: inout (data: Data, offset: Data.Index)) throws -> Float {
    return Float(bitPattern: try readInt(&reader))
}

fileprivate func readDouble(_ reader: inout (data: Data, offset: Data.Index)) throws -> Double {
    return Double(bitPattern: try readInt(&reader))
}

fileprivate func hasRemaining(_ reader: (data: Data, offset: Data.Index)) -> Bool {
    return reader.offset < reader.data.count
}


fileprivate func createWriter() -> [UInt8] {
    return []
}

fileprivate func writeBytes<S>(_ writer: inout [UInt8], _ byteArr: S) where S: Sequence, S.Element == UInt8 {
    writer.append(contentsOf: byteArr)
}

fileprivate func writeInt<T: FixedWidthInteger>(_ writer: inout [UInt8], _ value: T) {
    var value = value.bigEndian
    withUnsafeBytes(of: &value) { writer.append(contentsOf: $0) }
}

fileprivate func writeFloat(_ writer: inout [UInt8], _ value: Float) {
    writeInt(&writer, value.bitPattern)
}

fileprivate func writeDouble(_ writer: inout [UInt8], _ value: Double) {
    writeInt(&writer, value.bitPattern)
}

fileprivate protocol FfiConverter {
    associatedtype FfiType
    associatedtype SwiftType

    static func lift(_ value: FfiType) throws -> SwiftType
    static func lower(_ value: SwiftType) -> FfiType
    static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType
    static func write(_ value: SwiftType, into buf: inout [UInt8])
}

fileprivate protocol FfiConverterPrimitive: FfiConverter where FfiType == SwiftType { }

extension FfiConverterPrimitive {
#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public static func lift(_ value: FfiType) throws -> SwiftType {
        return value
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public static func lower(_ value: SwiftType) -> FfiType {
        return value
    }
}

fileprivate protocol FfiConverterRustBuffer: FfiConverter where FfiType == RustBuffer {}

extension FfiConverterRustBuffer {
#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public static func lift(_ buf: RustBuffer) throws -> SwiftType {
        var reader = createReader(data: Data(rustBuffer: buf))
        let value = try read(from: &reader)
        if hasRemaining(reader) {
            throw UniffiInternalError.incompleteData
        }
        buf.deallocate()
        return value
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public static func lower(_ value: SwiftType) -> RustBuffer {
          var writer = createWriter()
          write(value, into: &writer)
          return RustBuffer(bytes: writer)
    }
}
fileprivate enum UniffiInternalError: LocalizedError {
    case bufferOverflow
    case incompleteData
    case unexpectedOptionalTag
    case unexpectedEnumCase
    case unexpectedNullPointer
    case unexpectedRustCallStatusCode
    case unexpectedRustCallError
    case unexpectedStaleHandle
    case rustPanic(_ message: String)

    public var errorDescription: String? {
        switch self {
        case .bufferOverflow: return "Reading the requested value would read past the end of the buffer"
        case .incompleteData: return "The buffer still has data after lifting its containing value"
        case .unexpectedOptionalTag: return "Unexpected optional tag; should be 0 or 1"
        case .unexpectedEnumCase: return "Raw enum value doesn't match any cases"
        case .unexpectedNullPointer: return "Raw pointer value was null"
        case .unexpectedRustCallStatusCode: return "Unexpected RustCallStatus code"
        case .unexpectedRustCallError: return "CALL_ERROR but no errorClass specified"
        case .unexpectedStaleHandle: return "The object in the handle map has been dropped already"
        case let .rustPanic(message): return message
        }
    }
}

fileprivate extension NSLock {
    func withLock<T>(f: () throws -> T) rethrows -> T {
        self.lock()
        defer { self.unlock() }
        return try f()
    }
}

fileprivate let CALL_SUCCESS: Int8 = 0
fileprivate let CALL_ERROR: Int8 = 1
fileprivate let CALL_UNEXPECTED_ERROR: Int8 = 2
fileprivate let CALL_CANCELLED: Int8 = 3

fileprivate extension RustCallStatus {
    init() {
        self.init(
            code: CALL_SUCCESS,
            errorBuf: RustBuffer.init(
                capacity: 0,
                len: 0,
                data: nil
            )
        )
    }
}

private func rustCall<T>(_ callback: (UnsafeMutablePointer<RustCallStatus>) -> T) throws -> T {
    let neverThrow: ((RustBuffer) throws -> Never)? = nil
    return try makeRustCall(callback, errorHandler: neverThrow)
}

private func rustCallWithError<T, E: Swift.Error>(
    _ errorHandler: @escaping (RustBuffer) throws -> E,
    _ callback: (UnsafeMutablePointer<RustCallStatus>) -> T) throws -> T {
    try makeRustCall(callback, errorHandler: errorHandler)
}

private func makeRustCall<T, E: Swift.Error>(
    _ callback: (UnsafeMutablePointer<RustCallStatus>) -> T,
    errorHandler: ((RustBuffer) throws -> E)?
) throws -> T {
    uniffiEnsureJellymcFfiInitialized()
    var callStatus = RustCallStatus.init()
    let returnedVal = callback(&callStatus)
    try uniffiCheckCallStatus(callStatus: callStatus, errorHandler: errorHandler)
    return returnedVal
}

private func uniffiCheckCallStatus<E: Swift.Error>(
    callStatus: RustCallStatus,
    errorHandler: ((RustBuffer) throws -> E)?
) throws {
    switch callStatus.code {
        case CALL_SUCCESS:
            return

        case CALL_ERROR:
            if let errorHandler = errorHandler {
                throw try errorHandler(callStatus.errorBuf)
            } else {
                callStatus.errorBuf.deallocate()
                throw UniffiInternalError.unexpectedRustCallError
            }

        case CALL_UNEXPECTED_ERROR:
            if callStatus.errorBuf.len > 0 {
                throw UniffiInternalError.rustPanic(try FfiConverterString.lift(callStatus.errorBuf))
            } else {
                callStatus.errorBuf.deallocate()
                throw UniffiInternalError.rustPanic("Rust panic")
            }

        case CALL_CANCELLED:
            fatalError("Cancellation not supported yet")

        default:
            throw UniffiInternalError.unexpectedRustCallStatusCode
    }
}

private func uniffiTraitInterfaceCall<T>(
    callStatus: UnsafeMutablePointer<RustCallStatus>,
    makeCall: () throws -> T,
    writeReturn: (T) -> ()
) {
    do {
        try writeReturn(makeCall())
    } catch let error {
        callStatus.pointee.code = CALL_UNEXPECTED_ERROR
        callStatus.pointee.errorBuf = FfiConverterString.lower(String(describing: error))
    }
}

private func uniffiTraitInterfaceCallWithError<T, E>(
    callStatus: UnsafeMutablePointer<RustCallStatus>,
    makeCall: () throws -> T,
    writeReturn: (T) -> (),
    lowerError: (E) -> RustBuffer
) {
    do {
        try writeReturn(makeCall())
    } catch let error as E {
        callStatus.pointee.code = CALL_ERROR
        callStatus.pointee.errorBuf = lowerError(error)
    } catch {
        callStatus.pointee.code = CALL_UNEXPECTED_ERROR
        callStatus.pointee.errorBuf = FfiConverterString.lower(String(describing: error))
    }
}
fileprivate let UNIFFI_HANDLEMAP_INITIAL: UInt64 = 1
fileprivate let UNIFFI_HANDLEMAP_DELTA: UInt64 = 2

fileprivate final class UniffiHandleMap<T>: @unchecked Sendable {
    private let lock = NSLock()
    private var map: [UInt64: T] = [:]
    private var currentHandle: UInt64 = UNIFFI_HANDLEMAP_INITIAL

    func insert(obj: T) -> UInt64 {
        lock.withLock {
            return doInsert(obj)
        }
    }

    private func doInsert(_ obj: T) -> UInt64 {
        let handle = currentHandle
        currentHandle += UNIFFI_HANDLEMAP_DELTA
        map[handle] = obj
        return handle
    }

     func get(handle: UInt64) throws -> T {
        try lock.withLock {
            guard let obj = map[handle] else {
                throw UniffiInternalError.unexpectedStaleHandle
            }
            return obj
        }
    }

     func clone(handle: UInt64) throws -> UInt64 {
        try lock.withLock {
            guard let obj = map[handle] else {
                throw UniffiInternalError.unexpectedStaleHandle
            }
            return doInsert(obj)
        }
    }

    @discardableResult
    func remove(handle: UInt64) throws -> T {
        try lock.withLock {
            guard let obj = map.removeValue(forKey: handle) else {
                throw UniffiInternalError.unexpectedStaleHandle
            }
            return obj
        }
    }

    var count: Int {
        get {
            map.count
        }
    }
}


private let IDX_CALLBACK_FREE: Int32 = 0
private let UNIFFI_CALLBACK_SUCCESS: Int32 = 0
private let UNIFFI_CALLBACK_ERROR: Int32 = 1
private let UNIFFI_CALLBACK_UNEXPECTED_ERROR: Int32 = 2

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterUInt16: FfiConverterPrimitive {
    typealias FfiType = UInt16
    typealias SwiftType = UInt16

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> UInt16 {
        return try lift(readInt(&buf))
    }

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterUInt32: FfiConverterPrimitive {
    typealias FfiType = UInt32
    typealias SwiftType = UInt32

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> UInt32 {
        return try lift(readInt(&buf))
    }

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterUInt64: FfiConverterPrimitive {
    typealias FfiType = UInt64
    typealias SwiftType = UInt64

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> UInt64 {
        return try lift(readInt(&buf))
    }

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterInt64: FfiConverterPrimitive {
    typealias FfiType = Int64
    typealias SwiftType = Int64

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Int64 {
        return try lift(readInt(&buf))
    }

    public static func write(_ value: Int64, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterDouble: FfiConverterPrimitive {
    typealias FfiType = Double
    typealias SwiftType = Double

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Double {
        return try lift(readDouble(&buf))
    }

    public static func write(_ value: Double, into buf: inout [UInt8]) {
        writeDouble(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterBool : FfiConverter {
    typealias FfiType = Int8
    typealias SwiftType = Bool

    public static func lift(_ value: Int8) throws -> Bool {
        return value != 0
    }

    public static func lower(_ value: Bool) -> Int8 {
        return value ? 1 : 0
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Bool {
        return try lift(readInt(&buf))
    }

    public static func write(_ value: Bool, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterString: FfiConverter {
    typealias SwiftType = String
    typealias FfiType = RustBuffer

    public static func lift(_ value: RustBuffer) throws -> String {
        defer {
            value.deallocate()
        }
        if value.data == nil {
            return String()
        }
        let bytes = UnsafeBufferPointer<UInt8>(start: value.data!, count: Int(value.len))
        return String(decoding: bytes, as: UTF8.self)
    }

    public static func lower(_ value: String) -> RustBuffer {
        return value.utf8CString.withUnsafeBufferPointer { ptr in
            ptr.withMemoryRebound(to: UInt8.self) { ptr in
                let buf = UnsafeBufferPointer(rebasing: ptr.prefix(upTo: ptr.count - 1))
                return RustBuffer.from(buf)
            }
        }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> String {
        let len: Int32 = try readInt(&buf)
        return String(decoding: try readBytes(&buf, count: Int(len)), as: UTF8.self)
    }

    public static func write(_ value: String, into buf: inout [UInt8]) {
        let len = Int32(value.utf8.count)
        writeInt(&buf, len)
        writeBytes(&buf, value.utf8)
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterData: FfiConverterRustBuffer {
    typealias SwiftType = Data

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Data {
        let len: Int32 = try readInt(&buf)
        return Data(try readBytes(&buf, count: Int(len)))
    }

    public static func write(_ value: Data, into buf: inout [UInt8]) {
        let len = Int32(value.count)
        writeInt(&buf, len)
        writeBytes(&buf, value)
    }
}




public protocol CaptionsObjectProtocol: AnyObject, Sendable {
    
    func cueCount()  -> Int64
    
    func firstStart()  -> Double?
    
    func textAt(time: Double)  -> String?
    
}
open class CaptionsObject: CaptionsObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_captionsobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_captionsobject(handle, $0) }
    }

    
public static func parsing(source: String) -> CaptionsObject  {
    return try!  FfiConverterTypeCaptionsObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_constructor_captionsobject_parsing(
        FfiConverterString.lower(source),uniffiCallStatus
    )
})
}
    

    
open func cueCount() -> Int64  {
    return try!  FfiConverterInt64.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_captionsobject_cue_count(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func firstStart() -> Double?  {
    return try!  FfiConverterOptionDouble.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_captionsobject_first_start(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func textAt(time: Double) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_captionsobject_text_at(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(time),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeCaptionsObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = CaptionsObject

    public static func lift(_ handle: UInt64) throws -> CaptionsObject {
        return CaptionsObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: CaptionsObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> CaptionsObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: CaptionsObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeCaptionsObject_lift(_ handle: UInt64) throws -> CaptionsObject {
    return try FfiConverterTypeCaptionsObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeCaptionsObject_lower(_ value: CaptionsObject) -> UInt64 {
    return FfiConverterTypeCaptionsObject.lower(value)
}






public protocol ChangeListener: AnyObject, Sendable {
    
    func changed() 
    
}
open class ChangeListenerImpl: ChangeListener, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_changelistener(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_changelistener(handle, $0) }
    }

    

    
open func changed()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_changelistener_changed(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfaceChangeListener {

    static let vtable: UniffiVTableCallbackInterfaceChangeListener = UniffiVTableCallbackInterfaceChangeListener(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeChangeListener.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface ChangeListener: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeChangeListener.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface ChangeListener: handle missing in uniffiClone")
            }
        },
        changed: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeChangeListener.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.changed(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceChangeListener> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceChangeListener>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitChangeListener() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_changelistener(UniffiCallbackInterfaceChangeListener.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeChangeListener: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<ChangeListener>()

    typealias FfiType = UInt64
    typealias SwiftType = ChangeListener

    public static func lift(_ handle: UInt64) throws -> ChangeListener {
        if ((handle & 1) == 0) {
            return ChangeListenerImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: ChangeListener) -> UInt64 {
         if let rustImpl = value as? ChangeListenerImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> ChangeListener {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: ChangeListener, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeChangeListener_lift(_ handle: UInt64) throws -> ChangeListener {
    return try FfiConverterTypeChangeListener.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeChangeListener_lower(_ value: ChangeListener) -> UInt64 {
    return FfiConverterTypeChangeListener.lower(value)
}






public protocol CoreAppProtocol: AnyObject, Sendable {
    
    func addAddress(text: String) async throws 
    
    func addToPlaylist(itemJson: String, playlistJson: String) async throws 
    
    func client()  -> CoreClient?
    
    func collections()  -> LibraryObject
    
    func deviceId()  -> String
    
    func downloads()  -> DownloadsObject
    
    func genres(libraryJson: String) throws  -> GenresObject
    
    func home()  -> HomeObject
    
    func isPlaying()  -> Bool
    
    func item(id: String, placeholderJson: String?) throws  -> ItemObject
    
    func library(browseJson: String) throws  -> LibraryObject
    
    func libraryFor(libraryJson: String) throws  -> LibraryObject
    
    func loadPlaylists() async 
    
    func localPlanJson(itemId: String, start: Double)  -> String?
    
    func lock()  -> LockObject
    
    func newPlaylist(name: String, itemJson: String) async throws 
    
    func playbackEnded() async 
    
    func playbackPreferencesJson(networkKind: String)  -> String
    
    func recommended(libraryJson: String) throws  -> RecommendedObject
    
    func reconnect() async 
    
    func remote()  -> RemoteObject
    
    func removeAddress(address: String) 
    
    func removeFromContinueWatching(itemJson: String) async throws 
    
    func restore() async 
    
    func search()  -> SearchObject
    
    func sendUnsentLog(reason: String, header: String) async  -> Bool
    
    func session(itemJson: String, preferencesJson: String, continuingJson: String, player: PlayerBridge, hooks: SessionHooks, sleepTimer: SleepTimerObject) throws  -> CoreSession
    
    func setPlayed(itemJson: String, played: Bool) async throws 
    
    func setPreferencesJson(json: String) throws 
    
    func setRemoteHooks(hooks: RemoteHooks) 
    
    func signIn(address: String, username: String, password: String) async throws 
    
    func signOut(tellServer: Bool) async 
    
    func sleepTimer()  -> SleepTimerObject
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func unlockWithPassword(password: String) async throws 
    
}
open class CoreApp: CoreAppProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_coreapp(self.handle, $0) }
    }
public convenience init(setup: AppSetup, secrets: SecretBridge, downloader: DownloaderBridge) {
    let handle =
        try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_constructor_coreapp_new(
        FfiConverterTypeAppSetup_lower(setup),
        FfiConverterTypeSecretBridge_lower(secrets),
        FfiConverterTypeDownloaderBridge_lower(downloader),uniffiCallStatus
    )
}
    self.init(unsafeFromHandle: handle)
}

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_coreapp(handle, $0) }
    }

    

    
open func addAddress(text: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_add_address(
                        self.uniffiCloneHandle(),FfiConverterString.lower(text)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func addToPlaylist(itemJson: String, playlistJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_add_to_playlist(
                        self.uniffiCloneHandle(),FfiConverterString.lower(itemJson),FfiConverterString.lower(playlistJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func client() -> CoreClient?  {
    return try!  FfiConverterOptionTypeCoreClient.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_client(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func collections() -> LibraryObject  {
    return try!  FfiConverterTypeLibraryObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_collections(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func deviceId() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_device_id(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func downloads() -> DownloadsObject  {
    return try!  FfiConverterTypeDownloadsObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_downloads(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func genres(libraryJson: String)throws  -> GenresObject  {
    return try  FfiConverterTypeGenresObject_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_genres(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(libraryJson),uniffiCallStatus
    )
})
}
    
open func home() -> HomeObject  {
    return try!  FfiConverterTypeHomeObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_home(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func isPlaying() -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_is_playing(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func item(id: String, placeholderJson: String?)throws  -> ItemObject  {
    return try  FfiConverterTypeItemObject_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_item(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(id),
        FfiConverterOptionString.lower(placeholderJson),uniffiCallStatus
    )
})
}
    
open func library(browseJson: String)throws  -> LibraryObject  {
    return try  FfiConverterTypeLibraryObject_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_library(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(browseJson),uniffiCallStatus
    )
})
}
    
open func libraryFor(libraryJson: String)throws  -> LibraryObject  {
    return try  FfiConverterTypeLibraryObject_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_library_for(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(libraryJson),uniffiCallStatus
    )
})
}
    
open func loadPlaylists()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_load_playlists(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func localPlanJson(itemId: String, start: Double) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_local_plan_json(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemId),
        FfiConverterDouble.lower(start),uniffiCallStatus
    )
})
}
    
open func lock() -> LockObject  {
    return try!  FfiConverterTypeLockObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_lock(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func newPlaylist(name: String, itemJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_new_playlist(
                        self.uniffiCloneHandle(),FfiConverterString.lower(name),FfiConverterString.lower(itemJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func playbackEnded()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_playback_ended(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func playbackPreferencesJson(networkKind: String) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_playback_preferences_json(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(networkKind),uniffiCallStatus
    )
})
}
    
open func recommended(libraryJson: String)throws  -> RecommendedObject  {
    return try  FfiConverterTypeRecommendedObject_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_recommended(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(libraryJson),uniffiCallStatus
    )
})
}
    
open func reconnect()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_reconnect(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func remote() -> RemoteObject  {
    return try!  FfiConverterTypeRemoteObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_remote(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func removeAddress(address: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_remove_address(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(address),uniffiCallStatus
    )
}
}
    
open func removeFromContinueWatching(itemJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_remove_from_continue_watching(
                        self.uniffiCloneHandle(),FfiConverterString.lower(itemJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func restore()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_restore(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func search() -> SearchObject  {
    return try!  FfiConverterTypeSearchObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_search(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func sendUnsentLog(reason: String, header: String)async  -> Bool  {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_send_unsent_log(
                        self.uniffiCloneHandle(),FfiConverterString.lower(reason),FfiConverterString.lower(header)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_i8,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_i8,
            freeFunc: ffi_jellymc_ffi_rust_future_free_i8,
            liftFunc: FfiConverterBool.lift,
            errorHandler: nil
            
        )
}
    
open func session(itemJson: String, preferencesJson: String, continuingJson: String, player: PlayerBridge, hooks: SessionHooks, sleepTimer: SleepTimerObject)throws  -> CoreSession  {
    return try  FfiConverterTypeCoreSession_lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_session(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),
        FfiConverterString.lower(preferencesJson),
        FfiConverterString.lower(continuingJson),
        FfiConverterTypePlayerBridge_lower(player),
        FfiConverterTypeSessionHooks_lower(hooks),
        FfiConverterTypeSleepTimerObject_lower(sleepTimer),uniffiCallStatus
    )
})
}
    
open func setPlayed(itemJson: String, played: Bool)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_set_played(
                        self.uniffiCloneHandle(),FfiConverterString.lower(itemJson),FfiConverterBool.lower(played)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func setPreferencesJson(json: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_set_preferences_json(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(json),uniffiCallStatus
    )
}
}
    
open func setRemoteHooks(hooks: RemoteHooks)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_set_remote_hooks(
            self.uniffiCloneHandle(),
        FfiConverterTypeRemoteHooks_lower(hooks),uniffiCallStatus
    )
}
}
    
open func signIn(address: String, username: String, password: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_sign_in(
                        self.uniffiCloneHandle(),FfiConverterString.lower(address),FfiConverterString.lower(username),FfiConverterString.lower(password)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func signOut(tellServer: Bool)async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_sign_out(
                        self.uniffiCloneHandle(),FfiConverterBool.lower(tellServer)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func sleepTimer() -> SleepTimerObject  {
    return try!  FfiConverterTypeSleepTimerObject_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_sleep_timer(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreapp_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func unlockWithPassword(password: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreapp_unlock_with_password(
                        self.uniffiCloneHandle(),FfiConverterString.lower(password)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeCoreApp: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = CoreApp

    public static func lift(_ handle: UInt64) throws -> CoreApp {
        return CoreApp(unsafeFromHandle: handle)
    }

    public static func lower(_ value: CoreApp) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> CoreApp {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: CoreApp, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeCoreApp_lift(_ handle: UInt64) throws -> CoreApp {
    return try FfiConverterTypeCoreApp.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeCoreApp_lower(_ value: CoreApp) -> UInt64 {
    return FfiConverterTypeCoreApp.lower(value)
}






public protocol CoreClientProtocol: AnyObject, Sendable {
    
    func baseUrl()  -> String
    
    func play(itemId: String, sessionId: String, start: Double?, mediaSourceId: String?, audioIndex: Int64?, subtitleIndex: Int64?) async throws 
    
    func remoteSessionsJson() async throws  -> String
    
    func sendLog(text: String) async throws 
    
    func token()  -> String?
    
    func userId()  -> String?
    
}
open class CoreClient: CoreClientProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_coreclient(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_coreclient(handle, $0) }
    }

    

    
open func baseUrl() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreclient_base_url(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func play(itemId: String, sessionId: String, start: Double?, mediaSourceId: String?, audioIndex: Int64?, subtitleIndex: Int64?)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreclient_play(
                        self.uniffiCloneHandle(),FfiConverterString.lower(itemId),FfiConverterString.lower(sessionId),FfiConverterOptionDouble.lower(start),FfiConverterOptionString.lower(mediaSourceId),FfiConverterOptionInt64.lower(audioIndex),FfiConverterOptionInt64.lower(subtitleIndex)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func remoteSessionsJson()async throws  -> String  {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreclient_remote_sessions_json(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_rust_buffer,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_rust_buffer,
            freeFunc: ffi_jellymc_ffi_rust_future_free_rust_buffer,
            liftFunc: FfiConverterString.lift,
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func sendLog(text: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coreclient_send_log(
                        self.uniffiCloneHandle(),FfiConverterString.lower(text)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func token() -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreclient_token(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func userId() -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coreclient_user_id(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeCoreClient: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = CoreClient

    public static func lift(_ handle: UInt64) throws -> CoreClient {
        return CoreClient(unsafeFromHandle: handle)
    }

    public static func lower(_ value: CoreClient) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> CoreClient {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: CoreClient, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeCoreClient_lift(_ handle: UInt64) throws -> CoreClient {
    return try FfiConverterTypeCoreClient.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeCoreClient_lower(_ value: CoreClient) -> UInt64 {
    return FfiConverterTypeCoreClient.lower(value)
}






public protocol CoreSessionProtocol: AnyObject, Sendable {
    
    func cancelCountdown() 
    
    func detailsJson()  -> String
    
    func dismissSkip() 
    
    func end() 
    
    func handle(event: EngineEvent) 
    
    func itemJson()  -> String
    
    func logName()  -> String
    
    func playNext(itemJson: String) throws 
    
    func previewJson(seconds: Double)  -> String?
    
    func progress()  -> SessionProgress
    
    func reload(audioIndex: Int64?, subtitleIndex: Int64?, forceTranscode: Bool) 
    
    func retryWithTranscode() 
    
    func seek(seconds: Double) 
    
    func selectAudio(streamIndex: Int64) 
    
    func selectSubtitle(streamIndex: Int64?) 
    
    func setMaxBitrate(bits: Int64) 
    
    func setPaused(paused: Bool) 
    
    func setRate(rate: Double) 
    
    func skip(seconds: Double) 
    
    func skipChapter(forward: Bool) 
    
    func skipSegment() 
    
    func start(optionsJson: String) async throws 
    
    func stop() 
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func subtitle()  -> String?
    
    func title()  -> String
    
    func togglePause() 
    
}
open class CoreSession: CoreSessionProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_coresession(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_coresession(handle, $0) }
    }

    

    
open func cancelCountdown()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_cancel_countdown(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func detailsJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_details_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func dismissSkip()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_dismiss_skip(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func end()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_end(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func handle(event: EngineEvent)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_handle(
            self.uniffiCloneHandle(),
        FfiConverterTypeEngineEvent_lower(event),uniffiCallStatus
    )
}
}
    
open func itemJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_item_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func logName() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_log_name(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func playNext(itemJson: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_play_next(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
}
}
    
open func previewJson(seconds: Double) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_preview_json(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
})
}
    
open func progress() -> SessionProgress  {
    return try!  FfiConverterTypeSessionProgress_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_progress(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func reload(audioIndex: Int64?, subtitleIndex: Int64?, forceTranscode: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_reload(
            self.uniffiCloneHandle(),
        FfiConverterOptionInt64.lower(audioIndex),
        FfiConverterOptionInt64.lower(subtitleIndex),
        FfiConverterBool.lower(forceTranscode),uniffiCallStatus
    )
}
}
    
open func retryWithTranscode()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_retry_with_transcode(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func seek(seconds: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_seek(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
}
}
    
open func selectAudio(streamIndex: Int64)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_select_audio(
            self.uniffiCloneHandle(),
        FfiConverterInt64.lower(streamIndex),uniffiCallStatus
    )
}
}
    
open func selectSubtitle(streamIndex: Int64?)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_select_subtitle(
            self.uniffiCloneHandle(),
        FfiConverterOptionInt64.lower(streamIndex),uniffiCallStatus
    )
}
}
    
open func setMaxBitrate(bits: Int64)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_set_max_bitrate(
            self.uniffiCloneHandle(),
        FfiConverterInt64.lower(bits),uniffiCallStatus
    )
}
}
    
open func setPaused(paused: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_set_paused(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(paused),uniffiCallStatus
    )
}
}
    
open func setRate(rate: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_set_rate(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(rate),uniffiCallStatus
    )
}
}
    
open func skip(seconds: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_skip(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
}
}
    
open func skipChapter(forward: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_skip_chapter(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(forward),uniffiCallStatus
    )
}
}
    
open func skipSegment()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_skip_segment(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func start(optionsJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_coresession_start(
                        self.uniffiCloneHandle(),FfiConverterString.lower(optionsJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func stop()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_stop(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func subtitle() -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_subtitle(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func title() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_title(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func togglePause()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_coresession_toggle_pause(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeCoreSession: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = CoreSession

    public static func lift(_ handle: UInt64) throws -> CoreSession {
        return CoreSession(unsafeFromHandle: handle)
    }

    public static func lower(_ value: CoreSession) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> CoreSession {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: CoreSession, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeCoreSession_lift(_ handle: UInt64) throws -> CoreSession {
    return try FfiConverterTypeCoreSession.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeCoreSession_lower(_ value: CoreSession) -> UInt64 {
    return FfiConverterTypeCoreSession.lower(value)
}






public protocol DownloadSinkProtocol: AnyObject, Sendable {
    
    func finished(id: String, stagedPath: String?, error: String?) 
    
    func progressed(id: String, fraction: Double, bytes: Int64?) 
    
}
open class DownloadSink: DownloadSinkProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_downloadsink(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_downloadsink(handle, $0) }
    }

    

    
open func finished(id: String, stagedPath: String?, error: String?)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsink_finished(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(id),
        FfiConverterOptionString.lower(stagedPath),
        FfiConverterOptionString.lower(error),uniffiCallStatus
    )
}
}
    
open func progressed(id: String, fraction: Double, bytes: Int64?)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsink_progressed(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(id),
        FfiConverterDouble.lower(fraction),
        FfiConverterOptionInt64.lower(bytes),uniffiCallStatus
    )
}
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeDownloadSink: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = DownloadSink

    public static func lift(_ handle: UInt64) throws -> DownloadSink {
        return DownloadSink(unsafeFromHandle: handle)
    }

    public static func lower(_ value: DownloadSink) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> DownloadSink {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: DownloadSink, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeDownloadSink_lift(_ handle: UInt64) throws -> DownloadSink {
    return try FfiConverterTypeDownloadSink.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeDownloadSink_lower(_ value: DownloadSink) -> UInt64 {
    return FfiConverterTypeDownloadSink.lower(value)
}






public protocol DownloaderBridge: AnyObject, Sendable {
    
    func attach(sink: DownloadSink) 
    
    func start(id: String, url: String) 
    
    func cancel(id: String) 
    
    func runningIds()  -> [String]
    
}
open class DownloaderBridgeImpl: DownloaderBridge, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_downloaderbridge(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_downloaderbridge(handle, $0) }
    }

    

    
open func attach(sink: DownloadSink)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloaderbridge_attach(
            self.uniffiCloneHandle(),
        FfiConverterTypeDownloadSink_lower(sink),uniffiCallStatus
    )
}
}
    
open func start(id: String, url: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloaderbridge_start(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(id),
        FfiConverterString.lower(url),uniffiCallStatus
    )
}
}
    
open func cancel(id: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloaderbridge_cancel(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(id),uniffiCallStatus
    )
}
}
    
open func runningIds() -> [String]  {
    return try!  FfiConverterSequenceString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloaderbridge_running_ids(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    

    
}



fileprivate struct UniffiCallbackInterfaceDownloaderBridge {

    static let vtable: UniffiVTableCallbackInterfaceDownloaderBridge = UniffiVTableCallbackInterfaceDownloaderBridge(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeDownloaderBridge.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface DownloaderBridge: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeDownloaderBridge.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface DownloaderBridge: handle missing in uniffiClone")
            }
        },
        attach: { (
            uniffiHandle: UInt64,
            sink: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeDownloaderBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.attach(
                     sink: try FfiConverterTypeDownloadSink_lift(sink)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        start: { (
            uniffiHandle: UInt64,
            id: RustBuffer,
            url: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let id = id
            nonisolated(unsafe) let url = url

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeDownloaderBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.start(
                     id: try FfiConverterString.lift(id),
                     url: try FfiConverterString.lift(url)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        cancel: { (
            uniffiHandle: UInt64,
            id: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let id = id

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeDownloaderBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.cancel(
                     id: try FfiConverterString.lift(id)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        runningIds: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutablePointer<RustBuffer>,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> [String] = {
                () throws -> [String] in
                guard let uniffiObj = try? FfiConverterTypeDownloaderBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.runningIds(
                )
            }

            
            let writeReturn = { uniffiOutReturn.pointee = FfiConverterSequenceString.lower($0) }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceDownloaderBridge> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceDownloaderBridge>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitDownloaderBridge() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_downloaderbridge(UniffiCallbackInterfaceDownloaderBridge.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeDownloaderBridge: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<DownloaderBridge>()

    typealias FfiType = UInt64
    typealias SwiftType = DownloaderBridge

    public static func lift(_ handle: UInt64) throws -> DownloaderBridge {
        if ((handle & 1) == 0) {
            return DownloaderBridgeImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: DownloaderBridge) -> UInt64 {
         if let rustImpl = value as? DownloaderBridgeImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> DownloaderBridge {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: DownloaderBridge, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeDownloaderBridge_lift(_ handle: UInt64) throws -> DownloaderBridge {
    return try FfiConverterTypeDownloaderBridge.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeDownloaderBridge_lower(_ value: DownloaderBridge) -> UInt64 {
    return FfiConverterTypeDownloaderBridge.lower(value)
}






public protocol DownloadsObjectProtocol: AnyObject, Sendable {
    
    func download(itemJson: String, qualityJson: String) throws 
    
    func downloadAll(episodesJson: String) async throws 
    
    func downloadForPlayer(itemJson: String) async throws 
    
    func recordsJson()  -> String
    
    func remove(itemId: String) 
    
    func retry(itemId: String) 
    
    func root()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func totalBytes()  -> Int64
    
}
open class DownloadsObject: DownloadsObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_downloadsobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_downloadsobject(handle, $0) }
    }

    

    
open func download(itemJson: String, qualityJson: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_download(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),
        FfiConverterString.lower(qualityJson),uniffiCallStatus
    )
}
}
    
open func downloadAll(episodesJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_downloadsobject_download_all(
                        self.uniffiCloneHandle(),FfiConverterString.lower(episodesJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func downloadForPlayer(itemJson: String)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_downloadsobject_download_for_player(
                        self.uniffiCloneHandle(),FfiConverterString.lower(itemJson)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func recordsJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_records_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func remove(itemId: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_remove(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemId),uniffiCallStatus
    )
}
}
    
open func retry(itemId: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_retry(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemId),uniffiCallStatus
    )
}
}
    
open func root() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_root(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func totalBytes() -> Int64  {
    return try!  FfiConverterInt64.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_downloadsobject_total_bytes(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeDownloadsObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = DownloadsObject

    public static func lift(_ handle: UInt64) throws -> DownloadsObject {
        return DownloadsObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: DownloadsObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> DownloadsObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: DownloadsObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeDownloadsObject_lift(_ handle: UInt64) throws -> DownloadsObject {
    return try FfiConverterTypeDownloadsObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeDownloadsObject_lower(_ value: DownloadsObject) -> UInt64 {
    return FfiConverterTypeDownloadsObject.lower(value)
}






public protocol GenresObjectProtocol: AnyObject, Sendable {
    
    func browseJson(genreJson: String) throws  -> String
    
    func genresJson()  -> String
    
    func load() async 
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
}
open class GenresObject: GenresObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_genresobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_genresobject(handle, $0) }
    }

    

    
open func browseJson(genreJson: String)throws  -> String  {
    return try  FfiConverterString.lift(try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_genresobject_browse_json(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(genreJson),uniffiCallStatus
    )
})
}
    
open func genresJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_genresobject_genres_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func load()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_genresobject_load(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_genresobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeGenresObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = GenresObject

    public static func lift(_ handle: UInt64) throws -> GenresObject {
        return GenresObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: GenresObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> GenresObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: GenresObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeGenresObject_lift(_ handle: UInt64) throws -> GenresObject {
    return try FfiConverterTypeGenresObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeGenresObject_lower(_ value: GenresObject) -> UInt64 {
    return FfiConverterTypeGenresObject.lower(value)
}






public protocol HomeObjectProtocol: AnyObject, Sendable {
    
    func load(force: Bool) async 
    
    func loadHomeSettings() async 
    
    func offlineRowsJson()  -> String
    
    func replace(itemJson: String) throws 
    
    func reset() 
    
    func setOnHome(libraryJson: String, shown: Bool) async throws 
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
}
open class HomeObject: HomeObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_homeobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_homeobject(handle, $0) }
    }

    

    
open func load(force: Bool)async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_homeobject_load(
                        self.uniffiCloneHandle(),FfiConverterBool.lower(force)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func loadHomeSettings()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_homeobject_load_home_settings(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func offlineRowsJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_homeobject_offline_rows_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func replace(itemJson: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_homeobject_replace(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
}
}
    
open func reset()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_homeobject_reset(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func setOnHome(libraryJson: String, shown: Bool)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_homeobject_set_on_home(
                        self.uniffiCloneHandle(),FfiConverterString.lower(libraryJson),FfiConverterBool.lower(shown)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_homeobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_homeobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeHomeObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = HomeObject

    public static func lift(_ handle: UInt64) throws -> HomeObject {
        return HomeObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: HomeObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> HomeObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: HomeObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeHomeObject_lift(_ handle: UInt64) throws -> HomeObject {
    return try FfiConverterTypeHomeObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeHomeObject_lower(_ value: HomeObject) -> UInt64 {
    return FfiConverterTypeHomeObject.lower(value)
}






public protocol ItemObjectProtocol: AnyObject, Sendable {
    
    func load() async 
    
    func setEpisodePlayed(episodeJson: String, played: Bool) async throws 
    
    func shuffledJson() async  -> String
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func toggleFavorite() async 
    
    func togglePlayed() async 
    
}
open class ItemObject: ItemObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_itemobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_itemobject(handle, $0) }
    }

    

    
open func load()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_itemobject_load(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func setEpisodePlayed(episodeJson: String, played: Bool)async throws   {
    return
        try  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_itemobject_set_episode_played(
                        self.uniffiCloneHandle(),FfiConverterString.lower(episodeJson),FfiConverterBool.lower(played)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: FfiConverterTypeCoreError_lift
        )
}
    
open func shuffledJson()async  -> String  {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_itemobject_shuffled_json(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_rust_buffer,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_rust_buffer,
            freeFunc: ffi_jellymc_ffi_rust_future_free_rust_buffer,
            liftFunc: FfiConverterString.lift,
            errorHandler: nil
            
        )
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_itemobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_itemobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func toggleFavorite()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_itemobject_toggle_favorite(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func togglePlayed()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_itemobject_toggle_played(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeItemObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = ItemObject

    public static func lift(_ handle: UInt64) throws -> ItemObject {
        return ItemObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: ItemObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> ItemObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: ItemObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeItemObject_lift(_ handle: UInt64) throws -> ItemObject {
    return try FfiConverterTypeItemObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeItemObject_lower(_ value: ItemObject) -> UInt64 {
    return FfiConverterTypeItemObject.lower(value)
}






public protocol LibraryObjectProtocol: AnyObject, Sendable {
    
    func activeFilters()  -> Int64
    
    func browseJson()  -> String
    
    func clearFilters() 
    
    func indexOf(letter: String) async  -> Int64?
    
    func load() async 
    
    func loadMore() async 
    
    func loadThrough(index: Int64) async 
    
    func setDescending(descending: Bool) 
    
    func setNarrowingJson(json: String) throws 
    
    func setSort(sort: String) throws 
    
    func shuffledJson(limit: Int64) async  -> String
    
    func snapshotJson()  -> String
    
    func style()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func title()  -> String
    
}
open class LibraryObject: LibraryObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_libraryobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_libraryobject(handle, $0) }
    }

    

    
open func activeFilters() -> Int64  {
    return try!  FfiConverterInt64.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_active_filters(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func browseJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_browse_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func clearFilters()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_clear_filters(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func indexOf(letter: String)async  -> Int64?  {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_libraryobject_index_of(
                        self.uniffiCloneHandle(),FfiConverterString.lower(letter)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_rust_buffer,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_rust_buffer,
            freeFunc: ffi_jellymc_ffi_rust_future_free_rust_buffer,
            liftFunc: FfiConverterOptionInt64.lift,
            errorHandler: nil
            
        )
}
    
open func load()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_libraryobject_load(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func loadMore()async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_libraryobject_load_more(
                        self.uniffiCloneHandle()
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func loadThrough(index: Int64)async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_libraryobject_load_through(
                        self.uniffiCloneHandle(),FfiConverterInt64.lower(index)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func setDescending(descending: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_set_descending(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(descending),uniffiCallStatus
    )
}
}
    
open func setNarrowingJson(json: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_set_narrowing_json(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(json),uniffiCallStatus
    )
}
}
    
open func setSort(sort: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_set_sort(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(sort),uniffiCallStatus
    )
}
}
    
open func shuffledJson(limit: Int64)async  -> String  {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_libraryobject_shuffled_json(
                        self.uniffiCloneHandle(),FfiConverterInt64.lower(limit)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_rust_buffer,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_rust_buffer,
            freeFunc: ffi_jellymc_ffi_rust_future_free_rust_buffer,
            liftFunc: FfiConverterString.lift,
            errorHandler: nil
            
        )
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func style() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_style(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func title() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_libraryobject_title(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeLibraryObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = LibraryObject

    public static func lift(_ handle: UInt64) throws -> LibraryObject {
        return LibraryObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: LibraryObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> LibraryObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: LibraryObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeLibraryObject_lift(_ handle: UInt64) throws -> LibraryObject {
    return try FfiConverterTypeLibraryObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeLibraryObject_lower(_ value: LibraryObject) -> UInt64 {
    return FfiConverterTypeLibraryObject.lower(value)
}






public protocol LockObjectProtocol: AnyObject, Sendable {
    
    func attempt(pin: String)  -> LockAttempt
    
    func becameActive(playing: Bool) 
    
    func becameInactive(playing: Bool) 
    
    func check(pin: String)  -> LockAttempt
    
    func enteredBackground(playing: Bool) 
    
    func lockNow() 
    
    func setDelay(seconds: Int64) throws 
    
    func setPin(pin: String) 
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func turnOff() 
    
    func waitUntil()  -> Double?
    
    func wentAway() 
    
}
open class LockObject: LockObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_lockobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_lockobject(handle, $0) }
    }

    

    
open func attempt(pin: String) -> LockAttempt  {
    return try!  FfiConverterTypeLockAttempt_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_attempt(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(pin),uniffiCallStatus
    )
})
}
    
open func becameActive(playing: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_became_active(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(playing),uniffiCallStatus
    )
}
}
    
open func becameInactive(playing: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_became_inactive(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(playing),uniffiCallStatus
    )
}
}
    
open func check(pin: String) -> LockAttempt  {
    return try!  FfiConverterTypeLockAttempt_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_check(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(pin),uniffiCallStatus
    )
})
}
    
open func enteredBackground(playing: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_entered_background(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(playing),uniffiCallStatus
    )
}
}
    
open func lockNow()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_lock_now(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func setDelay(seconds: Int64)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_set_delay(
            self.uniffiCloneHandle(),
        FfiConverterInt64.lower(seconds),uniffiCallStatus
    )
}
}
    
open func setPin(pin: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_set_pin(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(pin),uniffiCallStatus
    )
}
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func turnOff()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_turn_off(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func waitUntil() -> Double?  {
    return try!  FfiConverterOptionDouble.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_wait_until(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func wentAway()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_lockobject_went_away(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeLockObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = LockObject

    public static func lift(_ handle: UInt64) throws -> LockObject {
        return LockObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: LockObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> LockObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: LockObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeLockObject_lift(_ handle: UInt64) throws -> LockObject {
    return try FfiConverterTypeLockObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeLockObject_lower(_ value: LockObject) -> UInt64 {
    return FfiConverterTypeLockObject.lower(value)
}






public protocol PlayerBridge: AnyObject, Sendable {
    
    func load(planJson: String) 
    
    func play() 
    
    func pause() 
    
    func seek(seconds: Double) 
    
    func setRate(rate: Double) 
    
    func selectAudio(streamIndex: Int64, planJson: String)  -> Bool
    
    func selectSubtitle(streamIndex: Int64?, planJson: String)  -> Bool
    
    func stop() 
    
}
open class PlayerBridgeImpl: PlayerBridge, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_playerbridge(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_playerbridge(handle, $0) }
    }

    

    
open func load(planJson: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_load(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(planJson),uniffiCallStatus
    )
}
}
    
open func play()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_play(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func pause()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_pause(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func seek(seconds: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_seek(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
}
}
    
open func setRate(rate: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_set_rate(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(rate),uniffiCallStatus
    )
}
}
    
open func selectAudio(streamIndex: Int64, planJson: String) -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_select_audio(
            self.uniffiCloneHandle(),
        FfiConverterInt64.lower(streamIndex),
        FfiConverterString.lower(planJson),uniffiCallStatus
    )
})
}
    
open func selectSubtitle(streamIndex: Int64?, planJson: String) -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_select_subtitle(
            self.uniffiCloneHandle(),
        FfiConverterOptionInt64.lower(streamIndex),
        FfiConverterString.lower(planJson),uniffiCallStatus
    )
})
}
    
open func stop()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_playerbridge_stop(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfacePlayerBridge {

    static let vtable: UniffiVTableCallbackInterfacePlayerBridge = UniffiVTableCallbackInterfacePlayerBridge(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypePlayerBridge.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface PlayerBridge: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypePlayerBridge.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface PlayerBridge: handle missing in uniffiClone")
            }
        },
        load: { (
            uniffiHandle: UInt64,
            planJson: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let planJson = planJson

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.load(
                     planJson: try FfiConverterString.lift(planJson)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        play: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.play(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        pause: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.pause(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        seek: { (
            uniffiHandle: UInt64,
            seconds: Double,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.seek(
                     seconds: try FfiConverterDouble.lift(seconds)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        setRate: { (
            uniffiHandle: UInt64,
            rate: Double,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.setRate(
                     rate: try FfiConverterDouble.lift(rate)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        selectAudio: { (
            uniffiHandle: UInt64,
            streamIndex: Int64,
            planJson: RustBuffer,
            uniffiOutReturn: UnsafeMutablePointer<Int8>,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let planJson = planJson

            let makeCall: @Sendable () throws -> Bool = {
                () throws -> Bool in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.selectAudio(
                     streamIndex: try FfiConverterInt64.lift(streamIndex),
                     planJson: try FfiConverterString.lift(planJson)
                )
            }

            
            let writeReturn = { uniffiOutReturn.pointee = FfiConverterBool.lower($0) }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        selectSubtitle: { (
            uniffiHandle: UInt64,
            streamIndex: RustBuffer,
            planJson: RustBuffer,
            uniffiOutReturn: UnsafeMutablePointer<Int8>,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let streamIndex = streamIndex
            nonisolated(unsafe) let planJson = planJson

            let makeCall: @Sendable () throws -> Bool = {
                () throws -> Bool in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.selectSubtitle(
                     streamIndex: try FfiConverterOptionInt64.lift(streamIndex),
                     planJson: try FfiConverterString.lift(planJson)
                )
            }

            
            let writeReturn = { uniffiOutReturn.pointee = FfiConverterBool.lower($0) }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        stop: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypePlayerBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.stop(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfacePlayerBridge> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfacePlayerBridge>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitPlayerBridge() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_playerbridge(UniffiCallbackInterfacePlayerBridge.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypePlayerBridge: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<PlayerBridge>()

    typealias FfiType = UInt64
    typealias SwiftType = PlayerBridge

    public static func lift(_ handle: UInt64) throws -> PlayerBridge {
        if ((handle & 1) == 0) {
            return PlayerBridgeImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: PlayerBridge) -> UInt64 {
         if let rustImpl = value as? PlayerBridgeImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> PlayerBridge {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: PlayerBridge, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypePlayerBridge_lift(_ handle: UInt64) throws -> PlayerBridge {
    return try FfiConverterTypePlayerBridge.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypePlayerBridge_lower(_ value: PlayerBridge) -> UInt64 {
    return FfiConverterTypePlayerBridge.lower(value)
}






public protocol RecommendedObjectProtocol: AnyObject, Sendable {
    
    func load(force: Bool) async 
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
}
open class RecommendedObject: RecommendedObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_recommendedobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_recommendedobject(handle, $0) }
    }

    

    
open func load(force: Bool)async   {
    return
        try!  await uniffiRustCallAsync(
            rustFutureFunc: {
                uniffi_jellymc_ffi_fn_method_recommendedobject_load(
                        self.uniffiCloneHandle(),FfiConverterBool.lower(force)
                )
            },
            pollFunc: ffi_jellymc_ffi_rust_future_poll_void,
            completeFunc: ffi_jellymc_ffi_rust_future_complete_void,
            freeFunc: ffi_jellymc_ffi_rust_future_free_void,
            liftFunc: { $0 },
            errorHandler: nil
            
        )
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_recommendedobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_recommendedobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeRecommendedObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = RecommendedObject

    public static func lift(_ handle: UInt64) throws -> RecommendedObject {
        return RecommendedObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: RecommendedObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> RecommendedObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: RecommendedObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeRecommendedObject_lift(_ handle: UInt64) throws -> RecommendedObject {
    return try FfiConverterTypeRecommendedObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeRecommendedObject_lower(_ value: RecommendedObject) -> UInt64 {
    return FfiConverterTypeRecommendedObject.lower(value)
}






public protocol RemoteHooks: AnyObject, Sendable {
    
    func play(itemJson: String, requestJson: String) 
    
    func message(header: String, text: String) 
    
    func command(commandJson: String) 
    
}
open class RemoteHooksImpl: RemoteHooks, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_remotehooks(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_remotehooks(handle, $0) }
    }

    

    
open func play(itemJson: String, requestJson: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remotehooks_play(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),
        FfiConverterString.lower(requestJson),uniffiCallStatus
    )
}
}
    
open func message(header: String, text: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remotehooks_message(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(header),
        FfiConverterString.lower(text),uniffiCallStatus
    )
}
}
    
open func command(commandJson: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remotehooks_command(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(commandJson),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfaceRemoteHooks {

    static let vtable: UniffiVTableCallbackInterfaceRemoteHooks = UniffiVTableCallbackInterfaceRemoteHooks(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeRemoteHooks.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface RemoteHooks: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeRemoteHooks.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface RemoteHooks: handle missing in uniffiClone")
            }
        },
        play: { (
            uniffiHandle: UInt64,
            itemJson: RustBuffer,
            requestJson: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let itemJson = itemJson
            nonisolated(unsafe) let requestJson = requestJson

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeRemoteHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.play(
                     itemJson: try FfiConverterString.lift(itemJson),
                     requestJson: try FfiConverterString.lift(requestJson)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        message: { (
            uniffiHandle: UInt64,
            header: RustBuffer,
            text: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let header = header
            nonisolated(unsafe) let text = text

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeRemoteHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.message(
                     header: try FfiConverterString.lift(header),
                     text: try FfiConverterString.lift(text)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        command: { (
            uniffiHandle: UInt64,
            commandJson: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let commandJson = commandJson

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeRemoteHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.command(
                     commandJson: try FfiConverterString.lift(commandJson)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceRemoteHooks> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceRemoteHooks>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitRemoteHooks() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_remotehooks(UniffiCallbackInterfaceRemoteHooks.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeRemoteHooks: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<RemoteHooks>()

    typealias FfiType = UInt64
    typealias SwiftType = RemoteHooks

    public static func lift(_ handle: UInt64) throws -> RemoteHooks {
        if ((handle & 1) == 0) {
            return RemoteHooksImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: RemoteHooks) -> UInt64 {
         if let rustImpl = value as? RemoteHooksImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> RemoteHooks {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: RemoteHooks, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeRemoteHooks_lift(_ handle: UInt64) throws -> RemoteHooks {
    return try FfiConverterTypeRemoteHooks.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeRemoteHooks_lower(_ value: RemoteHooks) -> UInt64 {
    return FfiConverterTypeRemoteHooks.lower(value)
}






public protocol RemoteObjectProtocol: AnyObject, Sendable {
    
    func follow(sessionJson: String, itemJson: String) throws 
    
    func isPaused()  -> Bool
    
    func next() 
    
    func positionAt(secondsSince1970: Double)  -> Double
    
    func seek(seconds: Double) 
    
    func setOnScreen(onScreen: Bool) 
    
    func skip(seconds: Double) 
    
    func snapshotJson()  -> String
    
    func start() 
    
    func stop() 
    
    func stopPlayback() 
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
    func togglePause() 
    
}
open class RemoteObject: RemoteObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_remoteobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_remoteobject(handle, $0) }
    }

    

    
open func follow(sessionJson: String, itemJson: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_follow(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(sessionJson),
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
}
}
    
open func isPaused() -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_is_paused(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func next()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_next(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func positionAt(secondsSince1970: Double) -> Double  {
    return try!  FfiConverterDouble.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_position_at(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(secondsSince1970),uniffiCallStatus
    )
})
}
    
open func seek(seconds: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_seek(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
}
}
    
open func setOnScreen(onScreen: Bool)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_set_on_screen(
            self.uniffiCloneHandle(),
        FfiConverterBool.lower(onScreen),uniffiCallStatus
    )
}
}
    
open func skip(seconds: Double)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_skip(
            self.uniffiCloneHandle(),
        FfiConverterDouble.lower(seconds),uniffiCallStatus
    )
}
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func start()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_start(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func stop()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_stop(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func stopPlayback()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_stop_playback(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    
open func togglePause()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_remoteobject_toggle_pause(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeRemoteObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = RemoteObject

    public static func lift(_ handle: UInt64) throws -> RemoteObject {
        return RemoteObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: RemoteObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> RemoteObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: RemoteObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeRemoteObject_lift(_ handle: UInt64) throws -> RemoteObject {
    return try FfiConverterTypeRemoteObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeRemoteObject_lower(_ value: RemoteObject) -> UInt64 {
    return FfiConverterTypeRemoteObject.lower(value)
}






public protocol SearchObjectProtocol: AnyObject, Sendable {
    
    func clearRecent() 
    
    func remember(searched: String?) 
    
    func setQuery(query: String) 
    
    func snapshotJson()  -> String
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
}
open class SearchObject: SearchObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_searchobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_searchobject(handle, $0) }
    }

    

    
open func clearRecent()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_searchobject_clear_recent(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    
open func remember(searched: String?)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_searchobject_remember(
            self.uniffiCloneHandle(),
        FfiConverterOptionString.lower(searched),uniffiCallStatus
    )
}
}
    
open func setQuery(query: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_searchobject_set_query(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(query),uniffiCallStatus
    )
}
}
    
open func snapshotJson() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_searchobject_snapshot_json(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_searchobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSearchObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = SearchObject

    public static func lift(_ handle: UInt64) throws -> SearchObject {
        return SearchObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: SearchObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SearchObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: SearchObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSearchObject_lift(_ handle: UInt64) throws -> SearchObject {
    return try FfiConverterTypeSearchObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSearchObject_lower(_ value: SearchObject) -> UInt64 {
    return FfiConverterTypeSearchObject.lower(value)
}






public protocol SecretBridge: AnyObject, Sendable {
    
    func read(account: String)  -> Data?
    
    func write(account: String, data: Data)  -> Bool
    
    func delete(account: String) 
    
}
open class SecretBridgeImpl: SecretBridge, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_secretbridge(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_secretbridge(handle, $0) }
    }

    

    
open func read(account: String) -> Data?  {
    return try!  FfiConverterOptionData.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_secretbridge_read(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(account),uniffiCallStatus
    )
})
}
    
open func write(account: String, data: Data) -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_secretbridge_write(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(account),
        FfiConverterData.lower(data),uniffiCallStatus
    )
})
}
    
open func delete(account: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_secretbridge_delete(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(account),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfaceSecretBridge {

    static let vtable: UniffiVTableCallbackInterfaceSecretBridge = UniffiVTableCallbackInterfaceSecretBridge(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeSecretBridge.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface SecretBridge: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeSecretBridge.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface SecretBridge: handle missing in uniffiClone")
            }
        },
        read: { (
            uniffiHandle: UInt64,
            account: RustBuffer,
            uniffiOutReturn: UnsafeMutablePointer<RustBuffer>,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let account = account

            let makeCall: @Sendable () throws -> Data? = {
                () throws -> Data? in
                guard let uniffiObj = try? FfiConverterTypeSecretBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.read(
                     account: try FfiConverterString.lift(account)
                )
            }

            
            let writeReturn = { uniffiOutReturn.pointee = FfiConverterOptionData.lower($0) }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        write: { (
            uniffiHandle: UInt64,
            account: RustBuffer,
            data: RustBuffer,
            uniffiOutReturn: UnsafeMutablePointer<Int8>,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let account = account
            nonisolated(unsafe) let data = data

            let makeCall: @Sendable () throws -> Bool = {
                () throws -> Bool in
                guard let uniffiObj = try? FfiConverterTypeSecretBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.write(
                     account: try FfiConverterString.lift(account),
                     data: try FfiConverterData.lift(data)
                )
            }

            
            let writeReturn = { uniffiOutReturn.pointee = FfiConverterBool.lower($0) }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        delete: { (
            uniffiHandle: UInt64,
            account: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let account = account

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeSecretBridge.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.delete(
                     account: try FfiConverterString.lift(account)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceSecretBridge> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceSecretBridge>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitSecretBridge() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_secretbridge(UniffiCallbackInterfaceSecretBridge.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSecretBridge: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<SecretBridge>()

    typealias FfiType = UInt64
    typealias SwiftType = SecretBridge

    public static func lift(_ handle: UInt64) throws -> SecretBridge {
        if ((handle & 1) == 0) {
            return SecretBridgeImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: SecretBridge) -> UInt64 {
         if let rustImpl = value as? SecretBridgeImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SecretBridge {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: SecretBridge, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSecretBridge_lift(_ handle: UInt64) throws -> SecretBridge {
    return try FfiConverterTypeSecretBridge.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSecretBridge_lower(_ value: SecretBridge) -> UInt64 {
    return FfiConverterTypeSecretBridge.lower(value)
}






public protocol SessionHooks: AnyObject, Sendable {
    
    func playNext(itemJson: String, continuingJson: String) 
    
    func finished() 
    
}
open class SessionHooksImpl: SessionHooks, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_sessionhooks(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_sessionhooks(handle, $0) }
    }

    

    
open func playNext(itemJson: String, continuingJson: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sessionhooks_play_next(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(itemJson),
        FfiConverterString.lower(continuingJson),uniffiCallStatus
    )
}
}
    
open func finished()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sessionhooks_finished(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfaceSessionHooks {

    static let vtable: UniffiVTableCallbackInterfaceSessionHooks = UniffiVTableCallbackInterfaceSessionHooks(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeSessionHooks.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface SessionHooks: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeSessionHooks.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface SessionHooks: handle missing in uniffiClone")
            }
        },
        playNext: { (
            uniffiHandle: UInt64,
            itemJson: RustBuffer,
            continuingJson: RustBuffer,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in
            nonisolated(unsafe) let itemJson = itemJson
            nonisolated(unsafe) let continuingJson = continuingJson

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeSessionHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.playNext(
                     itemJson: try FfiConverterString.lift(itemJson),
                     continuingJson: try FfiConverterString.lift(continuingJson)
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        },
        finished: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeSessionHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.finished(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceSessionHooks> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceSessionHooks>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitSessionHooks() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_sessionhooks(UniffiCallbackInterfaceSessionHooks.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSessionHooks: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<SessionHooks>()

    typealias FfiType = UInt64
    typealias SwiftType = SessionHooks

    public static func lift(_ handle: UInt64) throws -> SessionHooks {
        if ((handle & 1) == 0) {
            return SessionHooksImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: SessionHooks) -> UInt64 {
         if let rustImpl = value as? SessionHooksImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SessionHooks {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: SessionHooks, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSessionHooks_lift(_ handle: UInt64) throws -> SessionHooks {
    return try FfiConverterTypeSessionHooks.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSessionHooks_lower(_ value: SessionHooks) -> UInt64 {
    return FfiConverterTypeSessionHooks.lower(value)
}






public protocol SleepHooks: AnyObject, Sendable {
    
    func fired() 
    
}
open class SleepHooksImpl: SleepHooks, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_sleephooks(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_sleephooks(handle, $0) }
    }

    

    
open func fired()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleephooks_fired(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}



fileprivate struct UniffiCallbackInterfaceSleepHooks {

    static let vtable: UniffiVTableCallbackInterfaceSleepHooks = UniffiVTableCallbackInterfaceSleepHooks(
        uniffiFree: { (uniffiHandle: UInt64) -> () in
            do {
                try FfiConverterTypeSleepHooks.handleMap.remove(handle: uniffiHandle)
            } catch {
                print("Uniffi callback interface SleepHooks: handle missing in uniffiFree")
            }
        },
        uniffiClone: { (uniffiHandle: UInt64) -> UInt64 in
            do {
                return try FfiConverterTypeSleepHooks.handleMap.clone(handle: uniffiHandle)
            } catch {
                fatalError("Uniffi callback interface SleepHooks: handle missing in uniffiClone")
            }
        },
        fired: { (
            uniffiHandle: UInt64,
            uniffiOutReturn: UnsafeMutableRawPointer,
            uniffiCallStatus: UnsafeMutablePointer<RustCallStatus>
        ) in

            let makeCall: @Sendable () throws -> () = {
                () throws -> () in
                guard let uniffiObj = try? FfiConverterTypeSleepHooks.handleMap.get(handle: uniffiHandle) else {
                    throw UniffiInternalError.unexpectedStaleHandle
                }
                return uniffiObj.fired(
                )
            }

            
            let writeReturn = { () }
            uniffiTraitInterfaceCall(
                callStatus: uniffiCallStatus,
                makeCall: makeCall,
                writeReturn: writeReturn
            )
        }
    )

    nonisolated(unsafe) static let vtablePtr: UnsafePointer<UniffiVTableCallbackInterfaceSleepHooks> = {
        let ptr = UnsafeMutablePointer<UniffiVTableCallbackInterfaceSleepHooks>.allocate(capacity: 1)
        ptr.initialize(to: vtable)
        return UnsafePointer(ptr)
    }()
}

private func uniffiCallbackInitSleepHooks() {
    uniffi_jellymc_ffi_fn_init_callback_vtable_sleephooks(UniffiCallbackInterfaceSleepHooks.vtablePtr)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSleepHooks: FfiConverter {
    fileprivate static let handleMap = UniffiHandleMap<SleepHooks>()

    typealias FfiType = UInt64
    typealias SwiftType = SleepHooks

    public static func lift(_ handle: UInt64) throws -> SleepHooks {
        if ((handle & 1) == 0) {
            return SleepHooksImpl(unsafeFromHandle: handle)
        } else {
            return try handleMap.remove(handle: handle)
        }
    }

    public static func lower(_ value: SleepHooks) -> UInt64 {
         if let rustImpl = value as? SleepHooksImpl {
            return rustImpl.uniffiCloneHandle()
         } else {
            return handleMap.insert(obj: value)
         }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SleepHooks {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: SleepHooks, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSleepHooks_lift(_ handle: UInt64) throws -> SleepHooks {
    return try FfiConverterTypeSleepHooks.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSleepHooks_lower(_ value: SleepHooks) -> UInt64 {
    return FfiConverterTypeSleepHooks.lower(value)
}






public protocol SleepTimerObjectProtocol: AnyObject, Sendable {
    
    func choice()  -> String
    
    func deadline()  -> Double?
    
    func itemEnded()  -> Bool
    
    func onFire(hooks: SleepHooks) 
    
    func set(choice: String) 
    
    func subscribe(listener: ChangeListener)  -> Subscription
    
}
open class SleepTimerObject: SleepTimerObjectProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_sleeptimerobject(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_sleeptimerobject(handle, $0) }
    }

    

    
open func choice() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_choice(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func deadline() -> Double?  {
    return try!  FfiConverterOptionDouble.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_deadline(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func itemEnded() -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_item_ended(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
})
}
    
open func onFire(hooks: SleepHooks)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_on_fire(
            self.uniffiCloneHandle(),
        FfiConverterTypeSleepHooks_lower(hooks),uniffiCallStatus
    )
}
}
    
open func set(choice: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_set(
            self.uniffiCloneHandle(),
        FfiConverterString.lower(choice),uniffiCallStatus
    )
}
}
    
open func subscribe(listener: ChangeListener) -> Subscription  {
    return try!  FfiConverterTypeSubscription_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_sleeptimerobject_subscribe(
            self.uniffiCloneHandle(),
        FfiConverterTypeChangeListener_lower(listener),uniffiCallStatus
    )
})
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSleepTimerObject: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = SleepTimerObject

    public static func lift(_ handle: UInt64) throws -> SleepTimerObject {
        return SleepTimerObject(unsafeFromHandle: handle)
    }

    public static func lower(_ value: SleepTimerObject) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SleepTimerObject {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: SleepTimerObject, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSleepTimerObject_lift(_ handle: UInt64) throws -> SleepTimerObject {
    return try FfiConverterTypeSleepTimerObject.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSleepTimerObject_lower(_ value: SleepTimerObject) -> UInt64 {
    return FfiConverterTypeSleepTimerObject.lower(value)
}






public protocol SubscriptionProtocol: AnyObject, Sendable {
    
    func cancel() 
    
}
open class Subscription: SubscriptionProtocol, @unchecked Sendable {
    fileprivate let handle: UInt64

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public struct NoHandle {
        public init() {}
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    required public init(unsafeFromHandle handle: UInt64) {
        self.handle = handle
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public init(noHandle: NoHandle) {
        self.handle = 0
    }

#if swift(>=5.8)
    @_documentation(visibility: private)
#endif
    public func uniffiCloneHandle() -> UInt64 {
        return try! rustCall { uniffi_jellymc_ffi_fn_clone_subscription(self.handle, $0) }
    }

    deinit {
        if handle == 0 {
            return
        }

        try! rustCall { uniffi_jellymc_ffi_fn_free_subscription(handle, $0) }
    }

    

    
open func cancel()  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_method_subscription_cancel(
            self.uniffiCloneHandle(),uniffiCallStatus
    )
}
}
    

    
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSubscription: FfiConverter {
    typealias FfiType = UInt64
    typealias SwiftType = Subscription

    public static func lift(_ handle: UInt64) throws -> Subscription {
        return Subscription(unsafeFromHandle: handle)
    }

    public static func lower(_ value: Subscription) -> UInt64 {
        return value.uniffiCloneHandle()
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> Subscription {
        let handle: UInt64 = try readInt(&buf)
        return try lift(handle)
    }

    public static func write(_ value: Subscription, into buf: inout [UInt8]) {
        writeInt(&buf, lower(value))
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSubscription_lift(_ handle: UInt64) throws -> Subscription {
    return try FfiConverterTypeSubscription.lift(handle)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSubscription_lower(_ value: Subscription) -> UInt64 {
    return FfiConverterTypeSubscription.lower(value)
}




public struct AppSetup: Equatable, Hashable {
    public var root: String
    public var cache: String
    public var deviceName: String
    public var version: String
    public var legacyDeviceId: String?
    public var legacyPreferences: Data?

    public init(root: String, cache: String, deviceName: String, version: String, legacyDeviceId: String?, legacyPreferences: Data?) {
        self.root = root
        self.cache = cache
        self.deviceName = deviceName
        self.version = version
        self.legacyDeviceId = legacyDeviceId
        self.legacyPreferences = legacyPreferences
    }

    

    
}

#if compiler(>=6)
extension AppSetup: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeAppSetup: FfiConverterRustBuffer {
    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> AppSetup {
        return
            try AppSetup(
                root: FfiConverterString.read(from: &buf), 
                cache: FfiConverterString.read(from: &buf), 
                deviceName: FfiConverterString.read(from: &buf), 
                version: FfiConverterString.read(from: &buf), 
                legacyDeviceId: FfiConverterOptionString.read(from: &buf), 
                legacyPreferences: FfiConverterOptionData.read(from: &buf)
        )
    }

    public static func write(_ value: AppSetup, into buf: inout [UInt8]) {
        FfiConverterString.write(value.root, into: &buf)
        FfiConverterString.write(value.cache, into: &buf)
        FfiConverterString.write(value.deviceName, into: &buf)
        FfiConverterString.write(value.version, into: &buf)
        FfiConverterOptionString.write(value.legacyDeviceId, into: &buf)
        FfiConverterOptionData.write(value.legacyPreferences, into: &buf)
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeAppSetup_lift(_ buf: RustBuffer) throws -> AppSetup {
    return try FfiConverterTypeAppSetup.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeAppSetup_lower(_ value: AppSetup) -> RustBuffer {
    return FfiConverterTypeAppSetup.lower(value)
}


public struct InitialTracks: Equatable, Hashable {
    public var audio: Int64?
    public var subtitle: Int64?

    public init(audio: Int64?, subtitle: Int64?) {
        self.audio = audio
        self.subtitle = subtitle
    }

    

    
}

#if compiler(>=6)
extension InitialTracks: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeInitialTracks: FfiConverterRustBuffer {
    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> InitialTracks {
        return
            try InitialTracks(
                audio: FfiConverterOptionInt64.read(from: &buf), 
                subtitle: FfiConverterOptionInt64.read(from: &buf)
        )
    }

    public static func write(_ value: InitialTracks, into buf: inout [UInt8]) {
        FfiConverterOptionInt64.write(value.audio, into: &buf)
        FfiConverterOptionInt64.write(value.subtitle, into: &buf)
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeInitialTracks_lift(_ buf: RustBuffer) throws -> InitialTracks {
    return try FfiConverterTypeInitialTracks.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeInitialTracks_lower(_ value: InitialTracks) -> RustBuffer {
    return FfiConverterTypeInitialTracks.lower(value)
}


public struct SessionProgress: Equatable, Hashable {
    public var position: Double
    public var duration: Double
    public var isPaused: Bool
    public var isBuffering: Bool
    public var countdown: Int64?
    public var hasEnded: Bool
    public var currentChapter: UInt32?
    public var countdownStart: Double?
    public var details: UInt64

    public init(position: Double, duration: Double, isPaused: Bool, isBuffering: Bool, countdown: Int64?, hasEnded: Bool, currentChapter: UInt32?, countdownStart: Double?, details: UInt64) {
        self.position = position
        self.duration = duration
        self.isPaused = isPaused
        self.isBuffering = isBuffering
        self.countdown = countdown
        self.hasEnded = hasEnded
        self.currentChapter = currentChapter
        self.countdownStart = countdownStart
        self.details = details
    }

    

    
}

#if compiler(>=6)
extension SessionProgress: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeSessionProgress: FfiConverterRustBuffer {
    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SessionProgress {
        return
            try SessionProgress(
                position: FfiConverterDouble.read(from: &buf), 
                duration: FfiConverterDouble.read(from: &buf), 
                isPaused: FfiConverterBool.read(from: &buf), 
                isBuffering: FfiConverterBool.read(from: &buf), 
                countdown: FfiConverterOptionInt64.read(from: &buf), 
                hasEnded: FfiConverterBool.read(from: &buf), 
                currentChapter: FfiConverterOptionUInt32.read(from: &buf), 
                countdownStart: FfiConverterOptionDouble.read(from: &buf), 
                details: FfiConverterUInt64.read(from: &buf)
        )
    }

    public static func write(_ value: SessionProgress, into buf: inout [UInt8]) {
        FfiConverterDouble.write(value.position, into: &buf)
        FfiConverterDouble.write(value.duration, into: &buf)
        FfiConverterBool.write(value.isPaused, into: &buf)
        FfiConverterBool.write(value.isBuffering, into: &buf)
        FfiConverterOptionInt64.write(value.countdown, into: &buf)
        FfiConverterBool.write(value.hasEnded, into: &buf)
        FfiConverterOptionUInt32.write(value.currentChapter, into: &buf)
        FfiConverterOptionDouble.write(value.countdownStart, into: &buf)
        FfiConverterUInt64.write(value.details, into: &buf)
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeSessionProgress_lift(_ buf: RustBuffer) throws -> SessionProgress {
    return try FfiConverterTypeSessionProgress.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeSessionProgress_lower(_ value: SessionProgress) -> RustBuffer {
    return FfiConverterTypeSessionProgress.lower(value)
}


public struct TitledValue: Equatable, Hashable {
    public var title: String
    public var value: String

    public init(title: String, value: String) {
        self.title = title
        self.value = value
    }

    

    
}

#if compiler(>=6)
extension TitledValue: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeTitledValue: FfiConverterRustBuffer {
    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> TitledValue {
        return
            try TitledValue(
                title: FfiConverterString.read(from: &buf), 
                value: FfiConverterString.read(from: &buf)
        )
    }

    public static func write(_ value: TitledValue, into buf: inout [UInt8]) {
        FfiConverterString.write(value.title, into: &buf)
        FfiConverterString.write(value.value, into: &buf)
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeTitledValue_lift(_ buf: RustBuffer) throws -> TitledValue {
    return try FfiConverterTypeTitledValue.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeTitledValue_lower(_ value: TitledValue) -> RustBuffer {
    return FfiConverterTypeTitledValue.lower(value)
}


public 
enum CoreError: Swift.Error, Equatable, Hashable, Foundation.LocalizedError {

    
    
    case Server(status: UInt16, message: String
    )
    case Failed(message: String
    )

    

    

    
    public var errorDescription: String? {
        String(reflecting: self)
    }
    
}

#if compiler(>=6)
extension CoreError: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeCoreError: FfiConverterRustBuffer {
    typealias SwiftType = CoreError

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> CoreError {
        let variant: Int32 = try readInt(&buf)
        switch variant {

        

        
        case 1: return .Server(
            status: try FfiConverterUInt16.read(from: &buf), 
            message: try FfiConverterString.read(from: &buf)
            )
        case 2: return .Failed(
            message: try FfiConverterString.read(from: &buf)
            )

         default: throw UniffiInternalError.unexpectedEnumCase
        }
    }

    public static func write(_ value: CoreError, into buf: inout [UInt8]) {
        switch value {

        

        
        
        case let .Server(status,message):
            writeInt(&buf, Int32(1))
            FfiConverterUInt16.write(status, into: &buf)
            FfiConverterString.write(message, into: &buf)
            
        
        case let .Failed(message):
            writeInt(&buf, Int32(2))
            FfiConverterString.write(message, into: &buf)
            
        }
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeCoreError_lift(_ buf: RustBuffer) throws -> CoreError {
    return try FfiConverterTypeCoreError.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeCoreError_lower(_ value: CoreError) -> RustBuffer {
    return FfiConverterTypeCoreError.lower(value)
}



public enum EngineEvent: Equatable, Hashable {
    
    case position(seconds: Double, duration: Double?
    )
    case paused(paused: Bool
    )
    case buffering(buffering: Bool
    )
    case ended
    case failed(message: String
    )





}

#if compiler(>=6)
extension EngineEvent: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeEngineEvent: FfiConverterRustBuffer {
    typealias SwiftType = EngineEvent

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> EngineEvent {
        let variant: Int32 = try readInt(&buf)
        switch variant {
        
        case 1: return .position(seconds: try FfiConverterDouble.read(from: &buf), duration: try FfiConverterOptionDouble.read(from: &buf)
        )
        
        case 2: return .paused(paused: try FfiConverterBool.read(from: &buf)
        )
        
        case 3: return .buffering(buffering: try FfiConverterBool.read(from: &buf)
        )
        
        case 4: return .ended
        
        case 5: return .failed(message: try FfiConverterString.read(from: &buf)
        )
        
        default: throw UniffiInternalError.unexpectedEnumCase
        }
    }

    public static func write(_ value: EngineEvent, into buf: inout [UInt8]) {
        switch value {
        
        
        case let .position(seconds,duration):
            writeInt(&buf, Int32(1))
            FfiConverterDouble.write(seconds, into: &buf)
            FfiConverterOptionDouble.write(duration, into: &buf)
            
        
        case let .paused(paused):
            writeInt(&buf, Int32(2))
            FfiConverterBool.write(paused, into: &buf)
            
        
        case let .buffering(buffering):
            writeInt(&buf, Int32(3))
            FfiConverterBool.write(buffering, into: &buf)
            
        
        case .ended:
            writeInt(&buf, Int32(4))
        
        
        case let .failed(message):
            writeInt(&buf, Int32(5))
            FfiConverterString.write(message, into: &buf)
            
        }
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeEngineEvent_lift(_ buf: RustBuffer) throws -> EngineEvent {
    return try FfiConverterTypeEngineEvent.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeEngineEvent_lower(_ value: EngineEvent) -> RustBuffer {
    return FfiConverterTypeEngineEvent.lower(value)
}




public enum LockAttempt: Equatable, Hashable {
    
    case unlocked
    case wrong(triesLeft: Int64
    )
    case wait(until: Double
    )





}

#if compiler(>=6)
extension LockAttempt: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeLockAttempt: FfiConverterRustBuffer {
    typealias SwiftType = LockAttempt

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> LockAttempt {
        let variant: Int32 = try readInt(&buf)
        switch variant {
        
        case 1: return .unlocked
        
        case 2: return .wrong(triesLeft: try FfiConverterInt64.read(from: &buf)
        )
        
        case 3: return .wait(until: try FfiConverterDouble.read(from: &buf)
        )
        
        default: throw UniffiInternalError.unexpectedEnumCase
        }
    }

    public static func write(_ value: LockAttempt, into buf: inout [UInt8]) {
        switch value {
        
        
        case .unlocked:
            writeInt(&buf, Int32(1))
        
        
        case let .wrong(triesLeft):
            writeInt(&buf, Int32(2))
            FfiConverterInt64.write(triesLeft, into: &buf)
            
        
        case let .wait(until):
            writeInt(&buf, Int32(3))
            FfiConverterDouble.write(until, into: &buf)
            
        }
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeLockAttempt_lift(_ buf: RustBuffer) throws -> LockAttempt {
    return try FfiConverterTypeLockAttempt.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeLockAttempt_lower(_ value: LockAttempt) -> RustBuffer {
    return FfiConverterTypeLockAttempt.lower(value)
}




public enum UnwatchedMark: Equatable, Hashable {
    
    case none
    case mark
    case count(count: Int64
    )





}

#if compiler(>=6)
extension UnwatchedMark: Sendable {}
#endif

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public struct FfiConverterTypeUnwatchedMark: FfiConverterRustBuffer {
    typealias SwiftType = UnwatchedMark

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> UnwatchedMark {
        let variant: Int32 = try readInt(&buf)
        switch variant {
        
        case 1: return .none
        
        case 2: return .mark
        
        case 3: return .count(count: try FfiConverterInt64.read(from: &buf)
        )
        
        default: throw UniffiInternalError.unexpectedEnumCase
        }
    }

    public static func write(_ value: UnwatchedMark, into buf: inout [UInt8]) {
        switch value {
        
        
        case .none:
            writeInt(&buf, Int32(1))
        
        
        case .mark:
            writeInt(&buf, Int32(2))
        
        
        case let .count(count):
            writeInt(&buf, Int32(3))
            FfiConverterInt64.write(count, into: &buf)
            
        }
    }
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
public func FfiConverterTypeUnwatchedMark_lift(_ buf: RustBuffer) throws -> UnwatchedMark {
    return try FfiConverterTypeUnwatchedMark.lift(buf)
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
@Sendable public func FfiConverterTypeUnwatchedMark_lower(_ value: UnwatchedMark) -> RustBuffer {
    return FfiConverterTypeUnwatchedMark.lower(value)
}


#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionUInt32: FfiConverterRustBuffer {
    typealias SwiftType = UInt32?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterUInt32.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterUInt32.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionInt64: FfiConverterRustBuffer {
    typealias SwiftType = Int64?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterInt64.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterInt64.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionDouble: FfiConverterRustBuffer {
    typealias SwiftType = Double?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterDouble.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterDouble.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionString: FfiConverterRustBuffer {
    typealias SwiftType = String?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterString.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterString.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionData: FfiConverterRustBuffer {
    typealias SwiftType = Data?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterData.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterData.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterOptionTypeCoreClient: FfiConverterRustBuffer {
    typealias SwiftType = CoreClient?

    public static func write(_ value: SwiftType, into buf: inout [UInt8]) {
        guard let value = value else {
            writeInt(&buf, Int8(0))
            return
        }
        writeInt(&buf, Int8(1))
        FfiConverterTypeCoreClient.write(value, into: &buf)
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> SwiftType {
        switch try readInt(&buf) as Int8 {
        case 0: return nil
        case 1: return try FfiConverterTypeCoreClient.read(from: &buf)
        default: throw UniffiInternalError.unexpectedOptionalTag
        }
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterSequenceString: FfiConverterRustBuffer {
    typealias SwiftType = [String]

    public static func write(_ value: [String], into buf: inout [UInt8]) {
        let len = Int32(value.count)
        writeInt(&buf, len)
        for item in value {
            FfiConverterString.write(item, into: &buf)
        }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> [String] {
        let len: Int32 = try readInt(&buf)
        var seq = [String]()
        seq.reserveCapacity(Int(len))
        for _ in 0 ..< len {
            seq.append(try FfiConverterString.read(from: &buf))
        }
        return seq
    }
}

#if swift(>=5.8)
@_documentation(visibility: private)
#endif
fileprivate struct FfiConverterSequenceTypeTitledValue: FfiConverterRustBuffer {
    typealias SwiftType = [TitledValue]

    public static func write(_ value: [TitledValue], into buf: inout [UInt8]) {
        let len = Int32(value.count)
        writeInt(&buf, len)
        for item in value {
            FfiConverterTypeTitledValue.write(item, into: &buf)
        }
    }

    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> [TitledValue] {
        let len: Int32 = try readInt(&buf)
        var seq = [TitledValue]()
        seq.reserveCapacity(Int(len))
        for _ in 0 ..< len {
            seq.append(try FfiConverterTypeTitledValue.read(from: &buf))
        }
        return seq
    }
}
private let UNIFFI_RUST_FUTURE_POLL_READY: Int8 = 0
private let UNIFFI_RUST_FUTURE_POLL_WAKE: Int8 = 1

fileprivate let uniffiContinuationHandleMap = UniffiHandleMap<UnsafeContinuation<Int8, Never>>()

fileprivate func uniffiRustCallAsync<F, T>(
    rustFutureFunc: () -> UInt64,
    pollFunc: (UInt64, @escaping UniffiRustFutureContinuationCallback, UInt64) -> (),
    completeFunc: (UInt64, UnsafeMutablePointer<RustCallStatus>) -> F,
    freeFunc: (UInt64) -> (),
    liftFunc: (F) throws -> T,
    errorHandler: ((RustBuffer) throws -> Swift.Error)?
) async throws -> T {
    uniffiEnsureJellymcFfiInitialized()
    let rustFuture = rustFutureFunc()
    defer {
        freeFunc(rustFuture)
    }
    var pollResult: Int8;
    repeat {
        pollResult = await withUnsafeContinuation {
            pollFunc(
                rustFuture,
                { handle, pollResult in
                    uniffiFutureContinuationCallback(handle: handle, pollResult: pollResult)
                },
                uniffiContinuationHandleMap.insert(obj: $0)
            )
        }
    } while pollResult != UNIFFI_RUST_FUTURE_POLL_READY

    return try liftFunc(makeRustCall(
        { completeFunc(rustFuture, $0) },
        errorHandler: errorHandler
    ))
}

fileprivate func uniffiFutureContinuationCallback(handle: UInt64, pollResult: Int8) {
    if let continuation = try? uniffiContinuationHandleMap.remove(handle: handle) {
        continuation.resume(returning: pollResult)
    } else {
        print("uniffiFutureContinuationCallback invalid handle")
    }
}
public func coreVersion() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_core_version(uniffiCallStatus
    )
})
}
public func artworkUrl(kind: String, itemJson: String, client: CoreClient, width: Int64) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_artwork_url(
        FfiConverterString.lower(kind),
        FfiConverterString.lower(itemJson),
        FfiConverterTypeCoreClient_lower(client),
        FfiConverterInt64.lower(width),uniffiCallStatus
    )
})
}
public func blurHashLightness(hash: String) -> Double?  {
    return try!  FfiConverterOptionDouble.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_blur_hash_lightness(
        FfiConverterString.lower(hash),uniffiCallStatus
    )
})
}
public func defaultSegmentAction(kind: String) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_default_segment_action(
        FfiConverterString.lower(kind),uniffiCallStatus
    )
})
}
public func diagnosticsPersist(directory: String)throws   {try rustCallWithError(FfiConverterTypeCoreError_lift) {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_diagnostics_persist(
        FfiConverterString.lower(directory),uniffiCallStatus
    )
}
}
public func diagnosticsRecord(category: String, message: String)  {try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_diagnostics_record(
        FfiConverterString.lower(category),
        FfiConverterString.lower(message),uniffiCallStatus
    )
}
}
public func diagnosticsText() -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_diagnostics_text(uniffiCallStatus
    )
})
}
public func homeShowsLatest(viewJson: String) -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_home_shows_latest(
        FfiConverterString.lower(viewJson),uniffiCallStatus
    )
})
}
public func initialTracks(preferencesJson: String, sourceJson: String, itemJson: String?) -> InitialTracks  {
    return try!  FfiConverterTypeInitialTracks_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_initial_tracks(
        FfiConverterString.lower(preferencesJson),
        FfiConverterString.lower(sourceJson),
        FfiConverterOptionString.lower(itemJson),uniffiCallStatus
    )
})
}
public func pinIsValid(pin: String) -> Bool  {
    return try!  FfiConverterBool.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_pin_is_valid(
        FfiConverterString.lower(pin),uniffiCallStatus
    )
})
}
public func presentationCardLines(itemJson: String, styleName: String, onParent: Bool) -> [String]  {
    return try!  FfiConverterSequenceString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_card_lines(
        FfiConverterString.lower(itemJson),
        FfiConverterString.lower(styleName),
        FfiConverterBool.lower(onParent),uniffiCallStatus
    )
})
}
public func presentationCastAndCrewJson(itemJson: String) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_cast_and_crew_json(
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
})
}
public func presentationClockTime(secondsSince1970: Double) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_clock_time(
        FfiConverterDouble.lower(secondsSince1970),uniffiCallStatus
    )
})
}
public func presentationCredits(itemJson: String) -> [TitledValue]  {
    return try!  FfiConverterSequenceTypeTitledValue.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_credits(
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
})
}
public func presentationMediaRows(sourceJson: String) -> [TitledValue]  {
    return try!  FfiConverterSequenceTypeTitledValue.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_media_rows(
        FfiConverterString.lower(sourceJson),uniffiCallStatus
    )
})
}
public func presentationMetaLine(itemJson: String, now: Double, episodeLabel: Bool) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_meta_line(
        FfiConverterString.lower(itemJson),
        FfiConverterDouble.lower(now),
        FfiConverterBool.lower(episodeLabel),uniffiCallStatus
    )
})
}
public func presentationPersonCard(personJson: String) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_person_card(
        FfiConverterString.lower(personJson),uniffiCallStatus
    )
})
}
public func presentationPlainText(html: String) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_plain_text(
        FfiConverterString.lower(html),uniffiCallStatus
    )
})
}
public func presentationPlayLabel(playableJson: String, pageJson: String) -> String  {
    return try!  FfiConverterString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_play_label(
        FfiConverterString.lower(playableJson),
        FfiConverterString.lower(pageJson),uniffiCallStatus
    )
})
}
public func presentationRatings(itemJson: String) -> [String]  {
    return try!  FfiConverterSequenceString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_ratings(
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
})
}
public func presentationUnwatched(itemJson: String) -> UnwatchedMark  {
    return try!  FfiConverterTypeUnwatchedMark_lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_presentation_unwatched(
        FfiConverterString.lower(itemJson),uniffiCallStatus
    )
})
}
public func webVttUrl(subtitleJson: String) -> String?  {
    return try!  FfiConverterOptionString.lift(try! rustCall() {
        uniffiCallStatus in
    uniffi_jellymc_ffi_fn_func_web_vtt_url(
        FfiConverterString.lower(subtitleJson),uniffiCallStatus
    )
})
}

private enum InitializationResult {
    case ok
    case contractVersionMismatch
    case apiChecksumMismatch
}
private let initializationResult: InitializationResult = {
    let bindings_contract_version = 33
    let scaffolding_contract_version = ffi_jellymc_ffi_uniffi_contract_version()
    if bindings_contract_version != scaffolding_contract_version {
        return InitializationResult.contractVersionMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_core_version() != 49115) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_artwork_url() != 42681) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_blur_hash_lightness() != 47119) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_default_segment_action() != 5930) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_diagnostics_persist() != 1738) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_diagnostics_record() != 36398) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_diagnostics_text() != 4619) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_home_shows_latest() != 19834) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_initial_tracks() != 17272) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_pin_is_valid() != 54741) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_card_lines() != 16185) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_cast_and_crew_json() != 44503) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_clock_time() != 57755) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_credits() != 63939) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_media_rows() != 7305) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_meta_line() != 51500) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_person_card() != 28658) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_plain_text() != 19272) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_play_label() != 16610) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_ratings() != 28833) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_presentation_unwatched() != 62204) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_func_web_vtt_url() != 60004) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_add_address() != 27552) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_add_to_playlist() != 47259) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_client() != 42178) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_collections() != 64566) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_device_id() != 31383) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_downloads() != 29508) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_genres() != 55285) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_home() != 63510) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_is_playing() != 61968) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_item() != 22670) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_library() != 18294) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_library_for() != 4366) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_load_playlists() != 65345) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_local_plan_json() != 25438) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_lock() != 11931) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_new_playlist() != 7981) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_playback_ended() != 7934) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_playback_preferences_json() != 46556) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_recommended() != 19721) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_reconnect() != 64819) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_remote() != 19542) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_remove_address() != 48110) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_remove_from_continue_watching() != 26692) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_restore() != 53607) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_search() != 25475) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_send_unsent_log() != 2768) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_session() != 2333) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_set_played() != 13903) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_set_preferences_json() != 6860) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_set_remote_hooks() != 63859) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_sign_in() != 65185) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_sign_out() != 5072) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_sleep_timer() != 41992) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_snapshot_json() != 17671) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_subscribe() != 13564) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreapp_unlock_with_password() != 9517) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_base_url() != 57324) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_play() != 34313) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_remote_sessions_json() != 16255) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_send_log() != 47226) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_token() != 1253) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coreclient_user_id() != 45848) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remotehooks_play() != 45674) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remotehooks_message() != 53743) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remotehooks_command() != 8675) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_changelistener_changed() != 7727) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsink_finished() != 9754) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsink_progressed() != 28789) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloaderbridge_attach() != 32554) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloaderbridge_start() != 9899) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloaderbridge_cancel() != 16550) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloaderbridge_running_ids() != 28710) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_load() != 6433) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_play() != 44691) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_pause() != 63040) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_seek() != 5931) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_set_rate() != 60225) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_select_audio() != 11901) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_select_subtitle() != 50519) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_playerbridge_stop() != 11293) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_secretbridge_read() != 29682) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_secretbridge_write() != 4913) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_secretbridge_delete() != 2732) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_subscription_cancel() != 55306) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_captionsobject_cue_count() != 13050) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_captionsobject_first_start() != 5068) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_captionsobject_text_at() != 7040) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_download() != 11697) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_download_all() != 56859) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_download_for_player() != 39029) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_records_json() != 65370) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_remove() != 45733) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_retry() != 43727) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_root() != 11754) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_subscribe() != 48955) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_downloadsobject_total_bytes() != 5274) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_genresobject_browse_json() != 41835) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_genresobject_genres_json() != 4345) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_genresobject_load() != 26663) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_genresobject_subscribe() != 22150) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_load() != 42600) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_load_home_settings() != 54101) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_offline_rows_json() != 45007) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_replace() != 51678) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_reset() != 22655) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_set_on_home() != 65415) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_snapshot_json() != 4403) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_homeobject_subscribe() != 2902) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_load() != 23129) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_set_episode_played() != 45634) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_shuffled_json() != 22446) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_snapshot_json() != 52628) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_subscribe() != 26657) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_toggle_favorite() != 3522) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_itemobject_toggle_played() != 531) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_active_filters() != 53473) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_browse_json() != 45321) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_clear_filters() != 16505) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_index_of() != 54906) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_load() != 64444) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_load_more() != 27193) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_load_through() != 35694) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_set_descending() != 16684) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_set_narrowing_json() != 23597) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_set_sort() != 29387) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_shuffled_json() != 64432) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_snapshot_json() != 42829) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_style() != 54477) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_subscribe() != 33121) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_libraryobject_title() != 18874) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_attempt() != 16470) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_became_active() != 16273) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_became_inactive() != 48160) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_check() != 38646) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_entered_background() != 7788) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_lock_now() != 52002) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_set_delay() != 26835) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_set_pin() != 54502) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_snapshot_json() != 44231) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_subscribe() != 37942) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_turn_off() != 9465) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_wait_until() != 37131) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_lockobject_went_away() != 49812) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_recommendedobject_load() != 19243) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_recommendedobject_snapshot_json() != 29953) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_recommendedobject_subscribe() != 275) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_follow() != 4113) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_is_paused() != 47735) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_next() != 9268) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_position_at() != 22142) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_seek() != 31880) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_set_on_screen() != 49860) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_skip() != 9950) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_snapshot_json() != 42145) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_start() != 39662) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_stop() != 48707) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_stop_playback() != 48051) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_subscribe() != 40549) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_remoteobject_toggle_pause() != 40100) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_searchobject_clear_recent() != 10562) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_searchobject_remember() != 45379) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_searchobject_set_query() != 18148) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_searchobject_snapshot_json() != 4681) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_searchobject_subscribe() != 18367) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleephooks_fired() != 40941) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_choice() != 51163) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_deadline() != 59982) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_item_ended() != 6600) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_on_fire() != 9965) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_set() != 38242) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sleeptimerobject_subscribe() != 57547) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_cancel_countdown() != 57929) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_details_json() != 58326) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_dismiss_skip() != 35595) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_end() != 46265) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_handle() != 42287) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_item_json() != 26723) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_log_name() != 12582) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_play_next() != 37540) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_preview_json() != 15647) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_progress() != 44618) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_reload() != 34429) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_retry_with_transcode() != 22324) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_seek() != 40863) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_select_audio() != 47548) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_select_subtitle() != 10213) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_set_max_bitrate() != 52734) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_set_paused() != 44421) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_set_rate() != 18831) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_skip() != 5460) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_skip_chapter() != 61605) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_skip_segment() != 37571) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_start() != 2785) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_stop() != 3155) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_subscribe() != 23585) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_subtitle() != 47407) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_title() != 18453) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_coresession_toggle_pause() != 61965) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sessionhooks_play_next() != 18293) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_method_sessionhooks_finished() != 30741) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_constructor_coreapp_new() != 5869) {
        return InitializationResult.apiChecksumMismatch
    }
    if (uniffi_jellymc_ffi_checksum_constructor_captionsobject_parsing() != 64365) {
        return InitializationResult.apiChecksumMismatch
    }

    uniffiCallbackInitChangeListener()
    uniffiCallbackInitDownloaderBridge()
    uniffiCallbackInitPlayerBridge()
    uniffiCallbackInitRemoteHooks()
    uniffiCallbackInitSecretBridge()
    uniffiCallbackInitSessionHooks()
    uniffiCallbackInitSleepHooks()
    return InitializationResult.ok
}()

public func uniffiEnsureJellymcFfiInitialized() {
    switch initializationResult {
    case .ok:
        break
    case .contractVersionMismatch:
        fatalError("UniFFI contract version mismatch: try cleaning and rebuilding your project")
    case .apiChecksumMismatch:
        fatalError("UniFFI API checksum mismatch: try cleaning and rebuilding your project")
    }
}

