import XCTest

/// Drives the packaged gate app on a device with real touches while Instruments records its frames.
@MainActor
final class GateBench: XCTestCase {
    private let app = XCUIApplication(bundleIdentifier: "com.elygpui.nsh.gate")

    override func setUp() async throws {
        continueAfterFailure = false
        app.launch()
    }

    private func find(_ label: String) -> XCUIElement {
        let element = app.descendants(matching: .any)[label].firstMatch
        XCTAssertTrue(element.waitForExistence(timeout: 10), "no \(label) in the app")
        for _ in 0..<12 where !element.isHittable {
            app.swipeUp()
        }
        XCTAssertTrue(element.isHittable, "\(label) stays off screen")
        return element
    }

    private func drag(_ element: XCUIElement, by distance: CGFloat, times: Int) {
        let center = element.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        for _ in 0..<times {
            for dy in [-distance, distance] {
                center.press(forDuration: 0.1, thenDragTo: center.withOffset(CGVector(dx: 0, dy: dy)),
                             withVelocity: .default, thenHoldForDuration: 0)
            }
        }
    }

    func testKnob() {
        drag(find("GAIN"), by: 120, times: 16)
    }

    func testFader() {
        drag(find("SEND"), by: 80, times: 16)
    }

    func testOscilloscope() {
        _ = find("SINE")
        Thread.sleep(forTimeInterval: 8)
    }

    func testDialog() {
        let open = find("ENVELOPE")
        for _ in 0..<10 {
            open.tap()
            let title = app.staticTexts["Envelope"]
            XCTAssertTrue(title.waitForExistence(timeout: 5))
            title.swipeDown(velocity: .fast)
            XCTAssertTrue(title.waitForNonExistence(timeout: 5))
        }
    }

    func testDataTable() {
        let table = find("MARKET DATA")
        for _ in 0..<6 {
            table.swipeUp(velocity: .fast)
        }
        for _ in 0..<6 {
            table.swipeDown(velocity: .fast)
        }
    }
}
