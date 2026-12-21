import Foundation

struct SubtitleOption: Sendable, Equatable {
    var language: String?
    var isMachineGenerated: Bool
}

enum SubtitleChoice {
    static func index(for stream: MediaStream?, among options: [SubtitleOption]) -> Int? {
        guard let stream else { return nil }
        let authored = options.indices.filter { !options[$0].isMachineGenerated }
        let wanted = stream.language.map(alpha3)
        let match = authored.first { index in
            guard let wanted, let language = options[index].language else { return false }
            return alpha3(language) == wanted
        }
        return match ?? authored.first
    }

    private static func alpha3(_ code: String) -> String {
        let language = Locale.LanguageCode(code)
        return language.identifier(.alpha3) ?? language.identifier
    }
}
