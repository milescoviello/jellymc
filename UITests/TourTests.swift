import XCTest

@MainActor
final class TourTests: XCTestCase {
    private let app = XCUIApplication()

    private func shot(_ name: String) {
        let attachment = XCTAttachment(screenshot: app.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    private func element(containing text: String, in query: XCUIElementQuery) -> XCUIElement {
        query.matching(NSPredicate(format: "label CONTAINS %@", text)).firstMatch
    }

    private func signIn(at server: String) {
        let signIn = app.buttons["Sign In"]
        guard signIn.waitForExistence(timeout: 60) else { return }
        shot("sign-in")
        let fields = app.textFields
        fields.element(boundBy: 0).tap()
        fields.element(boundBy: 0).typeText(server)
        fields.element(boundBy: 1).tap()
        fields.element(boundBy: 1).typeText("jellymc")
        app.secureTextFields.firstMatch.tap()
        app.secureTextFields.firstMatch.typeText("jellymc")
        shot("sign-in-filled")
        signIn.tap()
    }

    func testTour() throws {
        guard let server = ProcessInfo.processInfo.environment["JELLYMC_TEST_SERVER"] else {
            throw XCTSkip("JELLYMC_TEST_SERVER names the tools/testserver address the tour signs in to.")
        }
        app.launch()
        signIn(at: server)

        XCTAssertTrue(app.tabBars.buttons["Home"].waitForExistence(timeout: 60))
        sleep(6)
        shot("home")

        app.tabBars.buttons["Libraries"].tap()
        sleep(6)
        shot("libraries")
        let movies = element(containing: "Movies", in: app.buttons)
        if movies.waitForExistence(timeout: 10) {
            movies.tap()
            sleep(5)
            shot("movies")
        }

        let film = element(containing: "Big Buck Bunny", in: app.buttons)
        XCTAssertTrue(film.waitForExistence(timeout: 20))
        film.tap()
        sleep(5)
        shot("item")

        let play = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Play' OR label BEGINSWITH 'Resume'")).firstMatch
        XCTAssertTrue(play.waitForExistence(timeout: 20))
        play.tap()
        sleep(12)
        shot("playing")
        let close = app.buttons["Close"]
        for attempt in 0 ..< 3 {
            app.tap()
            if close.waitForExistence(timeout: 2) {
                if attempt == 0 { shot("player-controls") }
                close.tap()
                break
            }
        }
        XCTAssertTrue(app.tabBars.buttons["Downloads"].waitForExistence(timeout: 20))
        sleep(4)
        shot("after-playing")

        app.tabBars.buttons["Downloads"].tap()
        sleep(5)
        shot("downloads")

        app.tabBars.buttons["Settings"].tap()
        sleep(5)
        shot("settings")

        let search = app.tabBars.buttons["Search"]
        if search.waitForExistence(timeout: 5) {
            search.tap()
            let field = app.searchFields.firstMatch
            if field.waitForExistence(timeout: 5) {
                field.tap()
                field.typeText("Sintel")
                sleep(4)
            }
            shot("search")
        }
    }
}
