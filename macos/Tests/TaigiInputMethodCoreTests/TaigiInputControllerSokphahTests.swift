// Sok-phah end to end: digits as tones over the live list, the focus that hands them to it, the keys drawn, the mini keyboard.

import InputMethodKit
@testable import TaigiInputMethodCore
import XCTest

@MainActor
final class TaigiInputControllerSokphahTests: XCTestCase {
    private var suiteName = ""
    private var userDefaults = UserDefaults.standard
    private var sessions: [Session] = []

    private struct Session {
        let controller: TaigiInputController
        let client: RecordingTextInputClient
        let presenter: RecordingCandidatePresenter

        @MainActor
        @discardableResult
        func type(_ text: String) throws -> Bool {
            var handled = false
            for character in text {
                handled = try controller.handle(TestFixtures.keyDownEvent(characters: String(character)), client: client)
            }
            return handled
        }
    }

    override func setUp() async throws {
        try await super.setUp()
        InstalledLexicon.installOnce()
        suiteName = "TaigiInputControllerSokphahTests.\(UUID().uuidString)"
        userDefaults = try XCTUnwrap(UserDefaults(suiteName: suiteName))
        userDefaults.set(true, forKey: SettingsStore.Keys.isSokphahEnabled.name)
        TpsKeyboardPanel.shared.hideNow()
    }

    override func tearDown() async throws {
        for session in sessions {
            session.controller.deactivateServer(session.client)
        }
        sessions.removeAll()
        TpsKeyboardPanel.shared.hideNow()
        userDefaults.removePersistentDomain(forName: suiteName)
        try await super.tearDown()
    }

    /// trace: `tj` = tâi without its tone; `5` over the live list is the
    /// tone (`shorthand-input-roadmap.md` D11).
    func testADigit_overTheLiveList_typesTheTone() throws {
        let session = try makeSession()
        try session.type("tj")
        XCTAssertTrue(session.presenter.isShowing)
        XCTAssertEqual(session.presenter.slotKeySet, .sokphahPassive)

        XCTAssertTrue(try session.type("5"))

        XCTAssertEqual(session.client.writes.last, .setMarkedText("tj5", selectionLocation: 3))
        XCTAssertTrue(session.presenter.isShowing)
    }

    /// `↓` hands the digits to the list and redraws its keys; Escape hands
    /// them back; the next Escape cancels.
    func testFocus_followsDownAndEscape() throws {
        let session = try makeSession()
        try session.type("tj")

        _ = try session.controller.handle(TestFixtures.arrowKeyDownEvent(.downArrow), client: session.client)
        XCTAssertEqual(session.presenter.slotKeySet, .digits)

        try session.type("\u{1B}")
        XCTAssertEqual(session.presenter.slotKeySet, .sokphahPassive)
        XCTAssertTrue(session.presenter.isShowing)

        try session.type("\u{1B}")
        XCTAssertFalse(session.presenter.isShowing)
    }

    func testThePassiveKeys_areTheCoresLabels() {
        let labels = (0 ..< HorizontalPageLayout.pageSize).map { CandidateSlotKeySet.sokphahPassive.label(forSlot: $0) }
        XCTAssertEqual(labels, ["", ";", "'", "/", "", "", "", "", ""])
    }

    /// trace: `sokphah_keyboard_rows` — 36 caps, a click on `5` the tone.
    func testTheMiniKeyboard_drawsAndTypesSokphah() throws {
        let session = try makeSession()
        session.controller.performShortcutAction(.showTpsKeyboard)
        XCTAssertEqual(TpsKeyboardPanel.shared.caps.count, 36)

        for key in ["t", "j", "5"] {
            TpsKeyboardPanel.shared.press(key)
        }

        XCTAssertEqual(session.client.writes.last, .setMarkedText("tj5", selectionLocation: 3))
    }

    /// Its positions are QWERTY's, whatever layout is stored; TPS masks it.
    func testTheMasks() throws {
        let store = SettingsStore(userDefaults: userDefaults)
        userDefaults.set("dvorak", forKey: SettingsStore.Keys.keyboardLayout.name)
        userDefaults.set(true, forKey: SettingsStore.Keys.isTelexGuideShown.name)
        XCTAssertEqual(store.keyReadingLayout, .qwerty)
        XCTAssertFalse(store.isTelexGuideWanted)
        XCTAssertEqual(store.candidateSlotKeySet, .digits)

        userDefaults.set(InputMode.tps.rawValue, forKey: SettingsStore.Keys.inputMode.name)
        XCTAssertFalse(store.isTypingSokphah)
        XCTAssertEqual(store.candidateSlotKeySet, .tpsDigits)
    }

    private func makeSession() throws -> Session {
        let client = RecordingTextInputClient()
        // The caret walk asks for the character the composition ends with.
        let caret = CGRect(x: 100, y: 200, width: 1, height: 16)
        client.caretRects = Dictionary(uniqueKeysWithValues: (0 ... 3).map { ($0, caret) })
        let presenter = RecordingCandidatePresenter()
        let controller = try TestFixtures.makeInputController()
        controller.settings = SettingsStore(userDefaults: userDefaults)
        controller.displayLanguageOverride = TestFixtures.makeDisplayLanguageStore(.hanji, userDefaults: userDefaults)
        controller.candidatePresenter = presenter
        controller.activateServer(client)
        let session = Session(controller: controller, client: client, presenter: presenter)
        sessions.append(session)
        return session
    }
}
