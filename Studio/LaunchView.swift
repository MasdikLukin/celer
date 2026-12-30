import Cocoa

// Installed above the project picker before WebKit paints its first frame.
final class LaunchView: NSView {
    private let started = CACurrentMediaTime()
    private let reduced = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
    private var finishing = false
    override var isFlipped: Bool { true }
    override var isOpaque: Bool { true }

    override init(frame: NSRect) {
        super.init(frame: frame)
        autoresizingMask = [.width, .height]
        wantsLayer = true
        let brand = LaunchBrand(frame: bounds)
        brand.autoresizingMask = [.width, .height]
        brand.wantsLayer = true
        addSubview(brand)
        setAccessibilityLabel("Celer Studio. Simple by design. Fast by nature.")
        if !reduced {
            let fade = CABasicAnimation(keyPath: "opacity")
            fade.fromValue = 0
            fade.toValue = 1
            fade.duration = 0.38
            fade.timingFunction = CAMediaTimingFunction(name: .easeOut)
            brand.layer?.add(fade, forKey: "appear")
        }
        // Don't trap the window behind the overlay if WebKit fails to start.
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) { [weak self] in
            self?.removeFromSuperview()
        }
    }

    required init?(coder: NSCoder) { fatalError("Only used programmatically") }

    override func draw(_ dirtyRect: NSRect) {
        let charcoal = NSColor(srgbRed: 0.059, green: 0.057, blue: 0.092, alpha: 1)
        charcoal.setFill()
        bounds.fill()
        let violet = NSColor(srgbRed: 0.29, green: 0.16, blue: 0.53, alpha: 1)
        let center = NSPoint(x: bounds.midX, y: bounds.height * 0.4)
        NSGradient(starting: violet.withAlphaComponent(0.46), ending: violet.withAlphaComponent(0))?
            .draw(fromCenter: center, radius: 0, toCenter: center,
                  radius: min(bounds.width * 0.5, bounds.height * 0.69), options: [])
    }

    func projectsReady() {
        guard !finishing else { return }
        finishing = true
        let delay = max(0, 1.45 - (CACurrentMediaTime() - started))
        DispatchQueue.main.asyncAfter(deadline: .now() + delay) { [weak self] in
            guard let self, self.superview != nil else { return }
            if self.reduced { self.removeFromSuperview(); return }
            NSAnimationContext.runAnimationGroup { context in
                context.duration = 0.28
                context.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
                self.animator().alphaValue = 0
            } completionHandler: { [weak self] in self?.removeFromSuperview() }
        }
    }

    override func mouseDown(with event: NSEvent) { removeFromSuperview() }
}

private final class LaunchBrand: NSView {
    override var isFlipped: Bool { true }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func draw(_ dirtyRect: NSRect) {
        let scale = min(1.32, max(0.8, bounds.height / 600))
        let mid = bounds.midX
        let top = bounds.midY - 137 * scale
        let unit = 0.59 * scale
        // The approved Celer mark, in the coordinate system of assets/brand/celer-logo.png.
        func face(_ points: [(CGFloat, CGFloat)], _ a: Int, _ b: Int) {
            func color(_ rgb: Int) -> NSColor {
                NSColor(srgbRed: CGFloat(rgb >> 16) / 255, green: CGFloat(rgb >> 8 & 255) / 255,
                        blue: CGFloat(rgb & 255) / 255, alpha: 1)
            }
            let path = NSBezierPath()
            for (i, p) in points.enumerated() {
                let pt = NSPoint(x: mid + (p.0 - 149) * unit, y: top + (p.1 - 20) * unit)
                if i == 0 { path.move(to: pt) } else { path.line(to: pt) }
            }
            path.close()
            NSGradient(starting: color(a), ending: color(b))?.draw(in: path, angle: 55)
        }
        face([(133,132),(184,150),(230,177),(161,216),(133,199)], 0x7434ce, 0xbc8aff)
        face([(50,83),(159,20),(248,71),(203,96),(155,67),(91,107)], 0x9455ff, 0xd3baff)
        face([(133,132),(248,70),(248,115),(133,178)], 0x6730d8, 0x9251ff)
        face([(50,83),(91,106),(91,171),(161,212),(160,252),(152,256),(50,196)], 0x8138fa, 0x5920ce)
        face([(161,212),(248,165),(248,197),(160,252)], 0x6826dc, 0x9d60ff)

        func line(_ text: String, y: CGFloat, size: CGFloat, weight: NSFont.Weight,
                  color: NSColor, spacing: CGFloat) {
            let title = NSAttributedString(string: text, attributes: [
                .font: NSFont.systemFont(ofSize: size * scale, weight: weight),
                .foregroundColor: color, .kern: spacing * scale
            ])
            title.draw(at: NSPoint(x: mid - title.size().width / 2, y: y))
        }
        line("Celer Studio", y: top + 161 * scale, size: 35, weight: .semibold,
             color: .white, spacing: -1.1)
        line("Simple by design. Fast by nature.", y: top + 224 * scale, size: 16, weight: .regular,
             color: NSColor(srgbRed: 0.79, green: 0.75, blue: 0.92, alpha: 1), spacing: 0.45)
    }
}
