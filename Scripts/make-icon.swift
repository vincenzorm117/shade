// Draws the app icon and writes it as an .icns file.
//
// Usage: swift Scripts/make-icon.swift Packaging/AppIcon.icns
import AppKit

/// Draws on a 1024-point canvas, which the context scales by `scale`. The shape follows Apple's icon grid: 824 points with a margin.
func drawIcon(scale: CGFloat) {
    let context = NSGraphicsContext.current!
    let tile = NSRect(x: 100, y: 100, width: 824, height: 824)
    let tilePath = NSBezierPath(roundedRect: tile, xRadius: 185, yRadius: 185)

    func color(_ hex: Int, _ alpha: CGFloat = 1) -> NSColor {
        NSColor(
            srgbRed: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: alpha
        )
    }
    func withShadow(_ alpha: CGFloat, blur: CGFloat, offset: CGFloat, _ draw: () -> Void) {
        context.saveGraphicsState()
        let shadow = NSShadow()
        shadow.shadowColor = NSColor.black.withAlphaComponent(alpha)
        // Unlike everything else, shadows ignore the context's scale.
        shadow.shadowBlurRadius = blur * scale
        shadow.shadowOffset = NSSize(width: 0, height: -offset * scale)
        shadow.set()
        draw()
        context.restoreGraphicsState()
    }
    func clipped(to path: NSBezierPath, _ draw: () -> Void) {
        context.saveGraphicsState()
        path.addClip()
        draw()
        context.restoreGraphicsState()
    }
    /// A light rim that fades towards the bottom, as on a pane of glass.
    func rim(_ rect: NSRect, radius: CGFloat, width: CGFloat, alpha: CGFloat) {
        let ring = NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius)
        ring.append(NSBezierPath(
            roundedRect: rect.insetBy(dx: width, dy: width), xRadius: radius - width, yRadius: radius - width
        ))
        ring.windingRule = .evenOdd
        clipped(to: ring) {
            NSGradient(colors: [.white.withAlphaComponent(alpha), .white.withAlphaComponent(alpha * 0.15)])!
                .draw(in: rect, angle: -90)
        }
    }

    // Background: dusk, from violet down to deep blue, with a glow at the top.
    withShadow(0.3, blur: 24, offset: 12) {
        color(0x241B5E).setFill()
        tilePath.fill()
    }
    clipped(to: tilePath) {
        NSGradient(colors: [color(0x8B6CF6), color(0x4A3FC8), color(0x1C1C58)])!.draw(in: tile, angle: -70)
        NSGradient(colors: [color(0xFF9FD2, 0.55), color(0xFF9FD2, 0)])!.draw(
            fromCenter: NSPoint(x: 300, y: 900), radius: 0, toCenter: NSPoint(x: 300, y: 900), radius: 620, options: []
        )
    }
    rim(tile, radius: 185, width: 6, alpha: 0.55)

    // A glass window, with the left half in front and filled.
    let window = NSRect(x: 232, y: 292, width: 560, height: 440)
    let windowPath = NSBezierPath(roundedRect: window, xRadius: 76, yRadius: 76)
    withShadow(0.28, blur: 44, offset: 20) {
        color(0x5B4FD6).setFill()
        windowPath.fill()
    }
    clipped(to: windowPath) {
        NSGradient(colors: [color(0xB9ABFF), color(0x6A5CE0)])!.draw(in: window, angle: -80)
    }
    rim(window, radius: 76, width: 7, alpha: 0.8)

    let pane = NSRect(x: window.minX + 34, y: window.minY + 34, width: 236, height: window.height - 68)
    let panePath = NSBezierPath(roundedRect: pane, xRadius: 46, yRadius: 46)
    withShadow(0.22, blur: 24, offset: 8) {
        NSColor.white.setFill()
        panePath.fill()
    }
    clipped(to: panePath) {
        NSGradient(colors: [.white, color(0xE3DEFF)])!.draw(in: pane, angle: -90)
    }
}

func png(size: Int) -> Data {
    let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
    )!
    NSGraphicsContext.saveGraphicsState()
    let context = NSGraphicsContext(bitmapImageRep: bitmap)!
    NSGraphicsContext.current = context
    context.imageInterpolation = .high
    let scale = CGFloat(size) / 1024
    context.cgContext.scaleBy(x: scale, y: scale)
    drawIcon(scale: scale)
    NSGraphicsContext.restoreGraphicsState()
    return bitmap.representation(using: .png, properties: [:])!
}

guard CommandLine.arguments.count == 2 else {
    print("usage: swift make-icon.swift <output.icns>")
    exit(64)
}
let output = URL(filePath: CommandLine.arguments[1])
let iconset = FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString).iconset")
try FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
defer { try? FileManager.default.removeItem(at: iconset) }
for points in [16, 32, 128, 256, 512] {
    try png(size: points).write(to: iconset.appending(path: "icon_\(points)x\(points).png"))
    try png(size: points * 2).write(to: iconset.appending(path: "icon_\(points)x\(points)@2x.png"))
}
let iconutil = Process()
iconutil.executableURL = URL(filePath: "/usr/bin/iconutil")
iconutil.arguments = ["--convert", "icns", "--output", output.path, iconset.path]
try iconutil.run()
iconutil.waitUntilExit()
exit(iconutil.terminationStatus)
