import Foundation
import ShadeCore

extension WindowAction {
    var localizedTitle: String {
        String(localized: String.LocalizationValue(title))
    }
}

extension Bundle {
    var shortVersion: String {
        object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "–"
    }
}
