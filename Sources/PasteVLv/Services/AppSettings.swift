import Carbon.HIToolbox
import Foundation

enum RetentionPolicy: String, CaseIterable, Identifiable {
    case oneDay
    case oneWeek
    case oneMonth
    case oneYear
    case forever

    var id: String { rawValue }

    var cutoffDate: Date? {
        let calendar = Calendar.current
        switch self {
        case .oneDay:
            return calendar.date(byAdding: .day, value: -1, to: Date())
        case .oneWeek:
            return calendar.date(byAdding: .day, value: -7, to: Date())
        case .oneMonth:
            return calendar.date(byAdding: .month, value: -1, to: Date())
        case .oneYear:
            return calendar.date(byAdding: .year, value: -1, to: Date())
        case .forever:
            return nil
        }
    }
}

enum BackupInterval: Int, CaseIterable, Identifiable {
    case oneHour = 1
    case threeHours = 3
    case sixHours = 6
    case twelveHours = 12
    case oneDay = 24

    var id: Int { rawValue }
    var seconds: TimeInterval { TimeInterval(rawValue) * 3600 }
}

enum BackupRetention: Int, CaseIterable, Identifiable {
    case sevenDays = 7
    case fifteenDays = 15
    case thirtyDays = 30

    var id: Int { rawValue }

    var cutoffDate: Date {
        Calendar.current.date(byAdding: .day, value: -rawValue, to: Date()) ?? Date()
    }
}

struct HotKeyShortcut: Codable, Equatable {
    let keyCode: UInt32
    let modifiers: UInt32
    let displayName: String

    static let defaultOpen = HotKeyShortcut(
        keyCode: UInt32(kVK_ANSI_Semicolon),
        modifiers: UInt32(cmdKey | shiftKey),
        displayName: "⇧⌘Ñ"
    )
}

final class AppSettings: ObservableObject {
    @Published var launchAtLoginEnabled: Bool {
        didSet { defaults.set(launchAtLoginEnabled, forKey: Keys.launchAtLoginEnabled) }
    }

    @Published var directPasteEnabled: Bool {
        didSet { defaults.set(directPasteEnabled, forKey: Keys.directPasteEnabled) }
    }

    @Published var pastePlainTextByDefault: Bool {
        didSet { defaults.set(pastePlainTextByDefault, forKey: Keys.pastePlainTextByDefault) }
    }

    @Published var soundEffectsEnabled: Bool {
        didSet { defaults.set(soundEffectsEnabled, forKey: Keys.soundEffectsEnabled) }
    }

    @Published var showMenuBarIcon: Bool {
        didSet { defaults.set(showMenuBarIcon, forKey: Keys.showMenuBarIcon) }
    }

    @Published var isCapturePaused: Bool {
        didSet { defaults.set(isCapturePaused, forKey: Keys.isCapturePaused) }
    }

    @Published var retentionPolicy: RetentionPolicy {
        didSet { defaults.set(retentionPolicy.rawValue, forKey: Keys.retentionPolicy) }
    }

    @Published var excludedBundleIDs: Set<String> {
        didSet { defaults.set(Array(excludedBundleIDs), forKey: Keys.excludedBundleIDs) }
    }

    @Published var openShortcut: HotKeyShortcut {
        didSet { saveShortcut(openShortcut, key: Keys.openShortcut) }
    }

    @Published var appLanguage: AppLanguage {
        didSet { defaults.set(appLanguage.rawValue, forKey: Keys.appLanguage) }
    }

    @Published var hiddenHistoryItemIDs: Set<UUID> {
        didSet { defaults.set(hiddenHistoryItemIDs.map(\.uuidString), forKey: Keys.hiddenHistoryItemIDs) }
    }

    @Published var backupsEnabled: Bool {
        didSet { defaults.set(backupsEnabled, forKey: Keys.backupsEnabled) }
    }

    @Published var backupInterval: BackupInterval {
        didSet { defaults.set(backupInterval.rawValue, forKey: Keys.backupInterval) }
    }

    @Published var backupRetention: BackupRetention {
        didSet { defaults.set(backupRetention.rawValue, forKey: Keys.backupRetention) }
    }

    /// Last time an automatic backup ran, even when nothing had changed.
    var lastBackupCheckAt: Date? {
        get { defaults.object(forKey: Keys.lastBackupCheckAt) as? Date }
        set { defaults.set(newValue, forKey: Keys.lastBackupCheckAt) }
    }

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        self.launchAtLoginEnabled = defaults.bool(forKey: Keys.launchAtLoginEnabled)
        self.directPasteEnabled = defaults.object(forKey: Keys.directPasteEnabled) as? Bool ?? true
        self.pastePlainTextByDefault = defaults.bool(forKey: Keys.pastePlainTextByDefault)
        self.soundEffectsEnabled = defaults.bool(forKey: Keys.soundEffectsEnabled)
        self.showMenuBarIcon = defaults.object(forKey: Keys.showMenuBarIcon) as? Bool ?? true
        self.isCapturePaused = defaults.bool(forKey: Keys.isCapturePaused)
        let retentionRaw = defaults.string(forKey: Keys.retentionPolicy) ?? RetentionPolicy.oneMonth.rawValue
        self.retentionPolicy = RetentionPolicy(rawValue: retentionRaw) ?? .oneMonth
        let excluded = defaults.stringArray(forKey: Keys.excludedBundleIDs) ?? []
        self.excludedBundleIDs = Set(excluded)
        self.openShortcut = Self.loadShortcut(defaults: defaults, key: Keys.openShortcut) ?? .defaultOpen
        self.appLanguage = AppLanguage(rawValue: defaults.string(forKey: Keys.appLanguage) ?? "") ?? .english
        self.backupsEnabled = defaults.object(forKey: Keys.backupsEnabled) as? Bool ?? true
        self.backupInterval = BackupInterval(rawValue: defaults.integer(forKey: Keys.backupInterval)) ?? .threeHours
        self.backupRetention = BackupRetention(rawValue: defaults.integer(forKey: Keys.backupRetention)) ?? .fifteenDays
        self.hiddenHistoryItemIDs = Set((defaults.stringArray(forKey: Keys.hiddenHistoryItemIDs) ?? []).compactMap(UUID.init(uuidString:)))
    }

    func toggleExcluded(bundleID: String) {
        if excludedBundleIDs.contains(bundleID) {
            excludedBundleIDs.remove(bundleID)
        } else {
            excludedBundleIDs.insert(bundleID)
        }
    }

    func hideFromHistory(_ itemIDs: Set<UUID>) {
        hiddenHistoryItemIDs.formUnion(itemIDs)
    }

    func restoreToHistory(_ itemIDs: Set<UUID>) {
        hiddenHistoryItemIDs.subtract(itemIDs)
    }

    private func saveShortcut(_ shortcut: HotKeyShortcut, key: String) {
        guard let data = try? JSONEncoder().encode(shortcut) else { return }
        defaults.set(data, forKey: key)
    }

    private static func loadShortcut(defaults: UserDefaults, key: String) -> HotKeyShortcut? {
        guard let data = defaults.data(forKey: key) else { return nil }
        return try? JSONDecoder().decode(HotKeyShortcut.self, from: data)
    }

    private enum Keys {
        static let launchAtLoginEnabled = "launchAtLoginEnabled"
        static let directPasteEnabled = "directPasteEnabled"
        static let pastePlainTextByDefault = "pastePlainTextByDefault"
        static let soundEffectsEnabled = "soundEffectsEnabled"
        static let showMenuBarIcon = "showMenuBarIcon"
        static let isCapturePaused = "isCapturePaused"
        static let retentionPolicy = "retentionPolicy"
        static let excludedBundleIDs = "excludedBundleIDs"
        static let openShortcut = "openShortcut"
        static let appLanguage = "appLanguage"
        static let hiddenHistoryItemIDs = "hiddenHistoryItemIDs"
        static let backupsEnabled = "backupsEnabled"
        static let backupInterval = "backupInterval"
        static let backupRetention = "backupRetention"
        static let lastBackupCheckAt = "lastBackupCheckAt"
    }
}
