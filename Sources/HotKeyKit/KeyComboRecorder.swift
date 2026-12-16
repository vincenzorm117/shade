import AppKit
import SwiftUI

/// A Liquid Glass control that shows a shortcut and records a new one when clicked.
///
/// Recording ends with Escape, a click elsewhere, the badge, or a usable key combo, which is
/// passed to `onRecord`. The control always shows `combo`, so `onRecord` may reject a combo
/// by leaving the model unchanged.
public struct KeyComboRecorder: View {
    /// Texts for the control's states, so that apps can localize them.
    public struct Labels {
        public var clickToRecord: String
        public var enterShortcut: String
        public var stopRecording: String
        public var useExisting: String
        public var clear: String

        public init(
            clickToRecord: String = "Click to record",
            enterShortcut: String = "Enter shortcut",
            stopRecording: String = "Stop recording",
            useExisting: String = "Use existing",
            clear: String = "Clear shortcut"
        ) {
            self.clickToRecord = clickToRecord
            self.enterShortcut = enterShortcut
            self.stopRecording = stopRecording
            self.useExisting = useExisting
            self.clear = clear
        }
    }

    private let combo: KeyCombo?
    private let labels: Labels
    private let onRecord: (KeyCombo) -> Void
    private let onClear: () -> Void

    @State private var session = RecordingSession()
    @State private var isHoveringBadge = false

    public init(
        combo: KeyCombo?,
        labels: Labels = Labels(),
        onRecord: @escaping (KeyCombo) -> Void,
        onClear: @escaping () -> Void
    ) {
        self.combo = combo
        self.labels = labels
        self.onRecord = onRecord
        self.onClear = onClear
    }

    public var body: some View {
        Button {
            session.start(onRecord: onRecord)
        } label: {
            Text(text)
                .foregroundStyle(isPlaceholder ? .secondary : .primary)
                .lineLimit(1)
                .minimumScaleFactor(0.8)
                .padding(.horizontal, 22)
                .frame(maxWidth: .infinity, minHeight: 24)
                .contentShape(.capsule)
        }
        .buttonStyle(.plain)
        .overlay(alignment: .trailing) { badge }
        .glassEffect(session.isRecording ? .regular.tint(.accentColor.opacity(0.35)).interactive() : .regular.interactive(), in: .capsule)
        .onHover { session.isPointerInside = $0 }
        .onDisappear { session.stop() }
        .animation(.snappy(duration: 0.2), value: session.isRecording)
    }

    private var isPlaceholder: Bool {
        session.isRecording ? session.heldModifiers.isEmpty : combo == nil
    }

    private var text: String {
        guard session.isRecording else { return combo?.displayString ?? labels.clickToRecord }
        if !session.heldModifiers.isEmpty { return session.heldModifiers.glyphs }
        if isHoveringBadge { return combo == nil ? labels.stopRecording : labels.useExisting }
        return labels.enterShortcut
    }

    @ViewBuilder
    private var badge: some View {
        if session.isRecording || combo != nil {
            Button {
                if session.isRecording { session.stop() } else { onClear() }
                isHoveringBadge = false
            } label: {
                Image(systemName: session.isRecording && combo != nil ? "arrow.uturn.backward.circle.fill" : "xmark.circle.fill")
                    .symbolRenderingMode(.hierarchical)
                    .foregroundStyle(.secondary)
                    .frame(width: 22, height: 24)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .padding(.trailing, 2)
            .onHover { isHoveringBadge = $0 }
            .accessibilityLabel(badgeLabel)
            .help(badgeLabel)
        }
    }

    private var badgeLabel: String {
        guard session.isRecording else { return labels.clear }
        return combo == nil ? labels.stopRecording : labels.useExisting
    }
}

/// Listens to the keyboard while a recorder is active. System shortcuts are off meanwhile.
@MainActor
@Observable
final class RecordingSession {
    private(set) var isRecording = false
    private(set) var heldModifiers: KeyCombo.Modifiers = []
    /// Clicks inside are left to the control's own buttons; clicks elsewhere end the recording.
    @ObservationIgnored var isPointerInside = false

    @ObservationIgnored private var monitor: Any?
    @ObservationIgnored private var resignObserver: (any NSObjectProtocol)?
    @ObservationIgnored private var onRecord: ((KeyCombo) -> Void)?

    func start(onRecord: @escaping (KeyCombo) -> Void) {
        guard !isRecording else { return }
        self.onRecord = onRecord
        isRecording = true
        SystemHotKeys.pause()
        monitor = NSEvent.addLocalMonitorForEvents(
            matching: [.keyDown, .flagsChanged, .leftMouseDown, .rightMouseDown]
        ) { [weak self] event in
            // Local monitors are always called on the main thread.
            nonisolated(unsafe) let event = event
            let isConsumed = MainActor.assumeIsolated { self?.handle(event) ?? false }
            return isConsumed ? nil : event
        }
        resignObserver = NotificationCenter.default.addObserver(
            forName: NSWindow.didResignKeyNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.stop() }
        }
    }

    func stop() {
        guard isRecording else { return }
        isRecording = false
        heldModifiers = []
        onRecord = nil
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
        if let resignObserver { NotificationCenter.default.removeObserver(resignObserver) }
        resignObserver = nil
        SystemHotKeys.resume()
    }

    /// Returns whether the event was meant for the recorder.
    func handle(_ event: NSEvent) -> Bool {
        switch event.type {
        case .flagsChanged:
            heldModifiers = KeyCombo.Modifiers(event.modifierFlags)
            return false
        case .keyDown:
            let combo = KeyCombo(event: event)
            if combo == KeyCombo("escape") {
                stop()
            } else if combo.isUsableAsShortcut {
                let onRecord = onRecord
                stop()
                onRecord?(combo)
            } else {
                NSSound.beep()
            }
            return true
        default:
            if !isPointerInside { stop() }
            return false
        }
    }
}
