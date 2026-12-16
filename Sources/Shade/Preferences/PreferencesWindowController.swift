import AppKit

@MainActor
final class PreferencesWindowController {
    private let model: PreferencesModel
    private lazy var window = FrostedWindow(
        title: "Shade \(Bundle.main.shortVersion)", content: PreferencesView(model: model)
    )

    init(model: PreferencesModel) {
        self.model = model
    }

    func show() {
        model.refresh()
        window.present()
    }
}
