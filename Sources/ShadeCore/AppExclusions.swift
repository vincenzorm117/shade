/// The apps in which shortcuts are turned off, identified by bundle ID.
public struct AppExclusions: Equatable, Sendable {
    /// Apps that never get shortcuts. The user can't change these from the menu.
    public let builtIn: Set<String>
    /// Apps the user has disabled shortcuts for.
    public private(set) var disabledByUser: Set<String>

    public init(builtIn: some Sequence<String>, disabledByUser: some Sequence<String>) {
        self.builtIn = Set(builtIn)
        self.disabledByUser = Set(disabledByUser)
    }

    public func allowsShortcuts(in bundleID: String?) -> Bool {
        guard let bundleID else { return true }
        return !builtIn.contains(bundleID) && !disabledByUser.contains(bundleID)
    }

    public mutating func toggleDisabled(_ bundleID: String) {
        if disabledByUser.remove(bundleID) == nil {
            disabledByUser.insert(bundleID)
        }
    }
}
