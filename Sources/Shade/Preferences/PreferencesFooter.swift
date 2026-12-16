import SwiftUI

/// Shows either what the modifier symbols mean or the app's options, with a button to switch.
struct PreferencesFooter: View {
    let model: PreferencesModel
    @State private var showsOptions = false

    var body: some View {
        HStack(spacing: 12) {
            ZStack {
                if showsOptions {
                    OptionsRow(model: model)
                        .transition(.move(edge: .trailing).combined(with: .opacity))
                } else {
                    ModifierLegend()
                        .transition(.move(edge: .leading).combined(with: .opacity))
                }
            }
            .frame(maxWidth: .infinity, minHeight: 56)

            Button {
                withAnimation(.snappy) { showsOptions.toggle() }
            } label: {
                Image(systemName: showsOptions ? "keyboard" : "gearshape")
                    .frame(width: 20, height: 20)
                    .contentTransition(.symbolEffect(.replace))
            }
            .buttonStyle(.glass)
            .buttonBorderShape(.circle)
            .help(showsOptions ? Text("Show modifier keys") : Text("Show options"))
            .accessibilityLabel(showsOptions ? Text("Show modifier keys") : Text("Show options"))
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

private struct OptionsRow: View {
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
    }
}
