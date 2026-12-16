import HotKeyKit
import ShadeCore
import SwiftUI

struct PreferencesView: View {
    let model: PreferencesModel

    var body: some View {
        VStack(spacing: 16) {
            HStack(alignment: .top, spacing: 16) {
                ShortcutCard(model: model, sections: [.placement, .halves, .corners])
                ShortcutCard(model: model, sections: [.displays, .thirds, .size, .history])
            }
            .fixedSize(horizontal: false, vertical: true)
            PreferencesFooter(model: model)
        }
        .padding([.horizontal, .bottom], 20)
        .padding(.top, 8)
        .frame(width: 660)
    }
}

/// A column of actions with their shortcut recorders.
private struct ShortcutCard: View {
    let model: PreferencesModel
    let sections: [WindowAction.Section]

    /// Changes with the keyboard layout, which determines how shortcuts are displayed.
    @State private var layoutVersion = 0

    var body: some View {
        GlassEffectContainer(spacing: 0) {
            Grid(alignment: .trailing, horizontalSpacing: 12, verticalSpacing: 8) {
                ForEach(sections, id: \.self) { section in
                    if section != sections.first {
                        Divider().gridCellUnsizedAxes(.horizontal).opacity(0.6)
                    }
                    ForEach(section.actions, id: \.self) { action in
                        GridRow {
                            Text(action.localizedTitle)
                                .lineLimit(1)
                                .fixedSize()
                            recorder(for: action)
                        }
                    }
                }
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(.quinary.opacity(0.7), in: .rect(cornerRadius: 20))
        .onReceive(NotificationCenter.default.publisher(
            for: NSTextInputContext.keyboardSelectionDidChangeNotification
        )) { _ in
            layoutVersion += 1
        }
    }

    private func recorder(for action: WindowAction) -> some View {
        KeyComboRecorder(
            combo: model.shortcuts.shortcuts[action],
            labels: .shade,
            onRecord: { model.record($0, for: action) },
            onClear: { model.shortcuts.setShortcut(nil, for: action) }
        )
        .id(layoutVersion)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(action.localizedTitle)
    }
}

extension KeyComboRecorder.Labels {
    static var shade: Self {
        Self(
            clickToRecord: String(localized: "Click to record"),
            enterShortcut: String(localized: "Enter shortcut"),
            stopRecording: String(localized: "Stop recording"),
            useExisting: String(localized: "Use existing"),
            clear: String(localized: "Clear shortcut")
        )
    }
}
