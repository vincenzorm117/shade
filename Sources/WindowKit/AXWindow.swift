import AppKit
import ApplicationServices

/// Another app's window, controlled through the Accessibility API.
/// The app using this must be trusted for Accessibility (see `Accessibility`).
@MainActor
public struct AXWindow: MovableWindow {
    private let element: AXUIElement

    /// The focused window of `app`, or `nil` if it has none or can't be reached.
    public init?(focusedIn app: NSRunningApplication) {
        let application = AXUIElementCreateApplication(app.processIdentifier)
        guard let value = Self.copyAttribute(kAXFocusedWindowAttribute, of: application),
              CFGetTypeID(value) == AXUIElementGetTypeID()
        else { return nil }
        element = value as! AXUIElement
    }

    public var frame: CGRect? {
        var origin = CGPoint.zero
        var size = CGSize.zero
        guard read(kAXPositionAttribute, as: .cgPoint, into: &origin),
              read(kAXSizeAttribute, as: .cgSize, into: &size)
        else { return nil }
        return CGRect(origin: origin, size: size)
    }

    public func requestFrame(_ frame: CGRect) {
        // Size goes first so the window fits where it is headed, and again at the end because
        // an app may have limited it to the space available at the old position.
        write(kAXSizeAttribute, .cgSize, frame.size)
        write(kAXPositionAttribute, .cgPoint, frame.origin)
        write(kAXSizeAttribute, .cgSize, frame.size)
    }

    public var isSheet: Bool { string(kAXRoleAttribute) == kAXSheetRole }
    public var isSystemDialog: Bool { string(kAXSubroleAttribute) == kAXSystemDialogSubrole }

    // MARK: - Attributes

    private static func copyAttribute(_ name: String, of element: AXUIElement) -> CFTypeRef? {
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
        return value
    }

    private func string(_ attribute: String) -> String? {
        Self.copyAttribute(attribute, of: element) as? String
    }

    private func read<T: BitwiseCopyable>(_ attribute: String, as type: AXValueType, into result: inout T) -> Bool {
        guard let value = Self.copyAttribute(attribute, of: element),
              CFGetTypeID(value) == AXValueGetTypeID()
        else { return false }
        return AXValueGetValue(value as! AXValue, type, &result)
    }

    private func write<T: BitwiseCopyable>(_ attribute: String, _ type: AXValueType, _ newValue: T) {
        var newValue = newValue
        guard let value = AXValueCreate(type, &newValue) else { return }
        AXUIElementSetAttributeValue(element, attribute as CFString, value)
    }
}
