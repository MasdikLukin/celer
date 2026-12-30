import Cocoa

@main struct WindowTest {
    static func main() {
        _ = NSApplication.shared
        let area = NSScreen.main!.visibleFrame
        let window = StudioWindow(contentRect: area.insetBy(dx: 120, dy: 90),
                                  styleMask: [.titled, .resizable, .fullSizeContentView, .closable, .miniaturizable],
                                  backing: .buffered, defer: false)
        window.titleVisibility = .hidden
        window.titlebarAppearsTransparent = true
        let initial = window.frame
        window.toggleMaximized(animated: false)
        precondition(window.frame == area && !window.styleMask.contains(.fullScreen))
        window.toggleMaximized(animated: false)
        precondition(window.frame == initial)
        print("Visible frame and restore OK")
    }
}
