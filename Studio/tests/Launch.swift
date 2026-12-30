import Cocoa

@main struct LaunchTest {
    static func main() throws {
        _ = NSApplication.shared
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 910, height: 600),
                              styleMask: [.titled, .fullSizeContentView], backing: .buffered, defer: false)
        let host = window.contentView!
        let overlay = LaunchView(frame: host.bounds)
        host.addSubview(overlay)
        overlay.projectsReady()
        overlay.projectsReady()
        RunLoop.main.run(until: Date().addingTimeInterval(0.5))
        precondition(overlay.superview === host)
        if CommandLine.arguments.count == 2 {
            let image = overlay.bitmapImageRepForCachingDisplay(in: overlay.bounds)!
            overlay.cacheDisplay(in: overlay.bounds, to: image)
            try image.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
        }
        host.setFrameSize(NSSize(width: 780, height: 490))
        precondition(overlay.frame == host.bounds && overlay.subviews.first?.frame == overlay.bounds)
        RunLoop.main.run(until: Date().addingTimeInterval(1.6))
        precondition(overlay.superview == nil)
        print("Launch view resize and dismissal OK")
    }
}
