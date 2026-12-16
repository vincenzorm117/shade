import Carbon.HIToolbox
import OSLog

/// Global keyboard shortcuts, each identified by an app-defined `ID` (an enum works well).
///
///     let hotKeys = HotKeyCenter<Action> { action in perform(action) }
///     hotKeys[.save] = KeyCombo("ctrl+alt+s")
///
/// Shortcuts stay registered for as long as the center exists, except while suspended.
@MainActor
public final class HotKeyCenter<ID: Hashable> {
    private let onPress: (ID) -> Void
    private var combos: [ID: KeyCombo] = [:]
    private var registrations: [ID: HotKeyRegistration] = [:]

    public init(onPress: @escaping (ID) -> Void) {
        self.onPress = onPress
    }

    /// While `true`, no shortcut fires and the keys reach other apps as usual.
    public var isSuspended = false {
        didSet {
            guard isSuspended != oldValue else { return }
            registrations.removeAll()
            if !isSuspended {
                for (id, combo) in combos { register(combo, for: id) }
            }
        }
    }

    /// The shortcut for `id`. Changes take effect immediately.
    public subscript(id: ID) -> KeyCombo? {
        get { combos[id] }
        set {
            guard combos[id] != newValue else { return }
            combos[id] = newValue
            registrations[id] = nil
            if let newValue, !isSuspended { register(newValue, for: id) }
        }
    }

    /// The `ID` that `combo` is assigned to, if any.
    public func id(using combo: KeyCombo) -> ID? {
        combos.first { $0.value == combo }?.key
    }

    private func register(_ combo: KeyCombo, for id: ID) {
        registrations[id] = HotKeyRegistration(combo) { [weak self] in self?.onPress(id) }
    }
}

/// One active system-wide hotkey. Unregisters itself when released.
@MainActor
private final class HotKeyRegistration {
    private let number: UInt32
    private nonisolated(unsafe) let reference: EventHotKeyRef

    init?(_ combo: KeyCombo, action: @escaping @MainActor () -> Void) {
        let number = HotKeyDispatcher.shared.add(action)
        var reference: EventHotKeyRef?
        let status = RegisterEventHotKey(
            UInt32(combo.keyCode), combo.modifiers.carbon,
            EventHotKeyID(signature: HotKeyDispatcher.signature, id: number),
            GetEventDispatcherTarget(), OptionBits(kEventHotKeyNoOptions), &reference
        )
        guard status == noErr, let reference else {
            HotKeyDispatcher.shared.remove(number)
            Logger(subsystem: "HotKeyKit", category: "HotKeyCenter")
                .error("Can't register \(combo.description, privacy: .public): error \(status)")
            return nil
        }
        self.number = number
        self.reference = reference
    }

    isolated deinit {
        UnregisterEventHotKey(reference)
        HotKeyDispatcher.shared.remove(number)
    }
}

/// Receives hotkey events from Carbon and runs the matching action.
@MainActor
private final class HotKeyDispatcher {
    static let shared = HotKeyDispatcher()
    static let signature: OSType = 0x484B_4954 // "HKIT"

    private var actions: [UInt32: @MainActor () -> Void] = [:]
    private var lastNumber: UInt32 = 0

    private init() {
        var eventType = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
        InstallEventHandler(GetEventDispatcherTarget(), { _, event, _ in
            var id = EventHotKeyID()
            let status = GetEventParameter(
                event, EventParamName(kEventParamDirectObject), EventParamType(typeEventHotKeyID),
                nil, MemoryLayout<EventHotKeyID>.size, nil, &id
            )
            guard status == noErr, id.signature == HotKeyDispatcher.signature else {
                return OSStatus(eventNotHandledErr)
            }
            // Carbon delivers application events on the main thread.
            let number = id.id
            return MainActor.assumeIsolated {
                guard let action = HotKeyDispatcher.shared.actions[number] else { return OSStatus(eventNotHandledErr) }
                action()
                return noErr
            }
        }, 1, &eventType, nil, nil)
    }

    func add(_ action: @escaping @MainActor () -> Void) -> UInt32 {
        lastNumber += 1
        actions[lastNumber] = action
        return lastNumber
    }

    func remove(_ number: UInt32) {
        actions[number] = nil
    }
}
