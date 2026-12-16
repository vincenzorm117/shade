import SwiftUI

/// What the modifier symbols mean, followed by the app's options.
struct PreferencesFooter: View {
    let model: PreferencesModel

    var body: some View {
        VStack(spacing: 16) {
            ModifierLegend()
            OptionsCard(model: model)
        }
    }
}

private struct ModifierLegend: View {
    private static let modifiers: [(symbol: String, name: LocalizedStringKey)] = [
        ("⌘", "Command"), ("⌥", "Option"), ("⌃", "Control"), ("⇧", "Shift"),
    ]

    var body: some View {
        HStack(spacing: 24) {
            ForEach(Self.modifiers, id: \.symbol) { modifier in
                HStack(spacing: 6) {
                    Text(modifier.symbol).font(.title3)
                    Text(modifier.name).foregroundStyle(.secondary)
                }
                .accessibilityElement(children: .combine)
            }
        }
        .frame(maxWidth: .infinity)
    }
}

private struct OptionsCard: View {
    let model: PreferencesModel

    var body: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 8) {
                Toggle("Launch Shade at login", isOn: Binding(
                    get: { model.opensAtLogin },
                    set: { model.setOpensAtLogin($0) }
                ))
                Picker("Run Shade", selection: Binding(
                    get: { model.showsStatusItem },
                    set: { model.setShowsStatusItem($0) }
                )) {
                    Text("in the menu bar").tag(true)
                    Text("in the background").tag(false)
                }
                .fixedSize()
            }
            Spacer()
            Button("Restore Defaults…") { model.restoreDefaults() }
                .buttonStyle(.glassProminent)
        }
        .padding(16)
        .background(.quinary.opacity(0.7), in: .rect(cornerRadius: 20))
    }
}
