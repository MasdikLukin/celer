import Cocoa

final class StudioWindow: NSWindow {
    private var mouseDownEvent: NSEvent?

    // WebKit identifies draggable chrome. AppKit moves the window, including
    // across displays, using the original event in window coordinates.
    func dragTitleBar() {
        guard let event = mouseDownEvent, NSEvent.pressedMouseButtons & 1 != 0,
              !styleMask.contains(.fullScreen) else { return }
        mouseDownEvent = nil
        performDrag(with: event)
    }

    private var restoreFrame: NSRect?

    func toggleMaximized(animated: Bool = true) {
        guard !styleMask.contains(.fullScreen), let area = screen?.visibleFrame else { return }
        let filled = abs(frame.minX-area.minX) <= 1 && abs(frame.maxX-area.maxX) <= 1
                  && abs(frame.minY-area.minY) <= 1 && abs(frame.maxY-area.maxY) <= 1
        if filled {
            // Frame autosave can reopen a window already filling the desktop.
            let previous = restoreFrame ?? area.insetBy(dx: area.width * 0.1, dy: area.height * 0.1)
            let width = min(area.width, max(minSize.width, previous.width))
            let height = min(area.height, max(minSize.height, previous.height))
            let target = NSRect(x: max(area.minX, min(area.maxX-width, previous.minX)),
                                y: max(area.minY, min(area.maxY-height, previous.minY)),
                                width: width, height: height)
            restoreFrame = nil
            setFrame(target, display: true, animate: animated)
        } else {
            restoreFrame = frame
            setFrame(area, display: true, animate: animated)
        }
    }

    // AppKit owns part of the transparent title bar. Let WebKit handle
    // its own toolbar and controls, and keep native buttons and drags intact.
    override func sendEvent(_ event: NSEvent) {
        if event.type == .leftMouseDown { mouseDownEvent = event }
        if event.type == .leftMouseUp { mouseDownEvent = nil }
        if event.type == .leftMouseDown, event.clickCount == 2,
           !styleMask.contains(.fullScreen), let content = contentView,
           let chrome = content.superview, event.locationInWindow.y >= contentLayoutRect.maxY,
           let hit = chrome.hitTest(event.locationInWindow), !hit.isDescendant(of: content),
           ![ButtonType.closeButton, .miniaturizeButton, .zoomButton].contains(where: { type in
               guard let button = standardWindowButton(type) else { return false }
               return hit.isDescendant(of: button)
           }) {
            toggleMaximized()
            return
        }
        super.sendEvent(event)
    }
}
