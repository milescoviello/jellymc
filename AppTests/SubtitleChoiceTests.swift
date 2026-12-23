import Testing
@testable import Jellymc

struct SubtitleChoiceTests {
    private let english = SubtitleOption(language: "en", isMachineGenerated: false)
    private let japanese = SubtitleOption(language: "ja", isMachineGenerated: false)
    private let generated = SubtitleOption(language: "en", isMachineGenerated: true)

    private func subtitle(_ language: String?) -> MediaStream {
        var stream = MediaStream(type: .subtitle, index: 3)
        stream.language = language
        return stream
    }

    @Test func matchesTheServersThreeLetterLanguage() {
        #expect(SubtitleChoice.index(for: subtitle("jpn"), among: [english, japanese]) == 1)
        #expect(SubtitleChoice.index(for: subtitle("eng"), among: [generated, english]) == 1)
    }

    @Test func neverPicksAGeneratedSubtitle() {
        #expect(SubtitleChoice.index(for: subtitle("eng"), among: [generated]) == nil)
        #expect(SubtitleChoice.index(for: subtitle("fra"), among: [generated, japanese]) == 1)
        #expect(SubtitleChoice.index(for: subtitle(nil), among: [generated, english]) == 1)
    }

    @Test func showsNothingWhenTheAppDrawsTheSubtitleOrNoneIsChosen() {
        #expect(SubtitleChoice.index(for: nil, among: [generated, english, japanese]) == nil)
    }
}
