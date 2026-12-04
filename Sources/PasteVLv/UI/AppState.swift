import AppKit
import Combine
import Foundation
import UniformTypeIdentifiers

@MainActor
final class AppState: ObservableObject {
    private struct DeletedItems {
        let items: [ClipboardItem]
        let hiddenFromHistoryItemIDs: Set<UUID>
    }

    @Published var items: [ClipboardItem] = []
    @Published var pinboards: [Pinboard] = []
    @Published var selectedPinboardID: UUID?
    @Published var searchText = "" {
        didSet { refreshItems(resetSelection: true) }
    }
    @Published var selectedItemID: UUID?
    @Published private(set) var selectedItemIDs: Set<UUID> = []
    @Published var newPinboardName = ""
    @Published var lastSourceAppName: String?
    @Published private(set) var panelPresentationID = UUID()

    @Published var launchAtLoginEnabled: Bool {
        didSet { settings.launchAtLoginEnabled = launchAtLoginEnabled }
    }

    @Published var directPasteEnabled: Bool {
        didSet { settings.directPasteEnabled = directPasteEnabled }
    }

    @Published var pastePlainTextByDefault: Bool {
        didSet { settings.pastePlainTextByDefault = pastePlainTextByDefault }
    }

    @Published var soundEffectsEnabled: Bool {
        didSet { settings.soundEffectsEnabled = soundEffectsEnabled }
    }

    @Published var showMenuBarIcon: Bool {
        didSet { settings.showMenuBarIcon = showMenuBarIcon }
    }

    @Published var isCapturePaused: Bool {
        didSet { settings.isCapturePaused = isCapturePaused }
    }

    @Published var retentionPolicy: RetentionPolicy {
        didSet {
            settings.retentionPolicy = retentionPolicy
            cleanupExpiredItems()
        }
    }

    @Published var openShortcut: HotKeyShortcut {
        didSet { settings.openShortcut = openShortcut }
    }

    @Published var appLanguage: AppLanguage {
        didSet { settings.appLanguage = appLanguage }
    }

    @Published var backupsEnabled: Bool {
        didSet {
            settings.backupsEnabled = backupsEnabled
            runScheduledBackupIfNeeded()
        }
    }

    @Published var backupInterval: BackupInterval {
        didSet {
            settings.backupInterval = backupInterval
            runScheduledBackupIfNeeded()
        }
    }

    @Published var backupRetention: BackupRetention {
        didSet {
            settings.backupRetention = backupRetention
            pruneSnapshots()
        }
    }

    /// Date of the newest snapshot on disk.
    @Published private(set) var lastBackupDate: Date?
    /// Changes every time snapshots are written, deleted or applied.
    @Published private(set) var backupRevision = UUID()

    var onOpenBackupHistory: (() -> Void)?

    private let repository: ClipboardRepository
    let settings: AppSettings
    let snapshotStore = SnapshotStore()
    private let backupScheduler = BackupScheduler()
    private let backupQueue = DispatchQueue(label: "dev.vlv.pastevlv.backups", qos: .utility)
    private var isBackupRunning = false
    private var deletionHistory: [DeletedItems] = []

    init(repository: ClipboardRepository, settings: AppSettings) {
        self.repository = repository
        self.settings = settings
        self.launchAtLoginEnabled = settings.launchAtLoginEnabled
        self.directPasteEnabled = settings.directPasteEnabled
        self.pastePlainTextByDefault = settings.pastePlainTextByDefault
        self.soundEffectsEnabled = settings.soundEffectsEnabled
        self.showMenuBarIcon = settings.showMenuBarIcon
        self.isCapturePaused = settings.isCapturePaused
        self.retentionPolicy = settings.retentionPolicy
        self.openShortcut = settings.openShortcut
        self.appLanguage = settings.appLanguage
        self.backupsEnabled = settings.backupsEnabled
        self.backupInterval = settings.backupInterval
        self.backupRetention = settings.backupRetention
    }

    func bootstrap() {
        repository.bootstrapPinboardsIfNeeded(language: appLanguage)
        refreshAll(resetSelection: true)
        lastBackupDate = snapshotStore.list().first?.createdAt
        // Snapshot before retention cleanup deletes expired items.
        runScheduledBackupIfNeeded()
        cleanupExpiredItems()
        backupScheduler.onTick = { [weak self] in
            self?.runScheduledBackupIfNeeded()
        }
        backupScheduler.start()
    }

    func refreshAll(resetSelection: Bool = false) {
        pinboards = repository.fetchPinboards()
        refreshItems(resetSelection: resetSelection)
    }

    func refreshItems(resetSelection: Bool = false) {
        let previousSelection = selectedItemID
        items = repository.fetchItems(
            search: searchText,
            pinboardID: selectedPinboardID,
            hiddenHistoryItemIDs: settings.hiddenHistoryItemIDs
        )
        lastSourceAppName = items.first?.sourceAppName

        if resetSelection {
            selectedItemID = items.first?.id
            selectedItemIDs = items.first.map { [$0.id] } ?? []
            return
        }

        if let previousSelection,
           items.contains(where: { $0.id == previousSelection }) {
            selectedItemID = previousSelection
        } else {
            selectedItemID = items.first?.id
        }

        selectedItemIDs.formIntersection(Set(items.map(\.id)))
        if selectedItemIDs.isEmpty, let selectedItemID {
            selectedItemIDs = [selectedItemID]
        }
    }

    func select(pinboardID: UUID?) {
        selectedPinboardID = pinboardID
        refreshItems(resetSelection: true)
    }

    func selectItem(id: UUID) {
        guard items.contains(where: { $0.id == id }) else { return }
        selectedItemID = id
        selectedItemIDs = [id]
    }

    func toggleItemSelection(id: UUID) {
        guard items.contains(where: { $0.id == id }) else { return }

        if selectedItemIDs.contains(id), selectedItemIDs.count > 1 {
            selectedItemIDs.remove(id)
            if selectedItemID == id {
                selectedItemID = items.first(where: { selectedItemIDs.contains($0.id) })?.id
            }
        } else {
            selectedItemIDs.insert(id)
            selectedItemID = id
        }
    }

    func selectItems(_ itemIDs: Set<UUID>) {
        let visibleItemIDs = Set(items.map(\.id))
        let selection = itemIDs.intersection(visibleItemIDs)
        guard !selection.isEmpty else { return }
        selectedItemIDs = selection
        selectedItemID = items.first(where: { selection.contains($0.id) })?.id
    }

    func selectAllItems() {
        let allItems = repository.fetchItems(
            search: searchText,
            pinboardID: selectedPinboardID,
            hiddenHistoryItemIDs: settings.hiddenHistoryItemIDs,
            limit: .max
        )
        selectedItemIDs = Set(allItems.map(\.id))
        selectedItemID = items.first?.id
    }

    func moveSelection(offset: Int, extendingSelection: Bool = false) {
        guard !items.isEmpty else {
            selectedItemID = nil
            return
        }

        let currentIndex = items.firstIndex(where: { $0.id == selectedItemID }) ?? 0
        let nextIndex = min(max(currentIndex + offset, 0), items.count - 1)
        selectedItemID = items[nextIndex].id
        if extendingSelection {
            selectedItemIDs.insert(items[nextIndex].id)
        } else {
            selectedItemIDs = [items[nextIndex].id]
        }
    }

    func prepareForPanelPresentation() {
        selectedPinboardID = nil
        refreshAll(resetSelection: true)
    }

    func notifyPanelPresented() {
        panelPresentationID = UUID()
    }

    func createPinboard() {
        repository.createPinboard(name: newPinboardName)
        newPinboardName = ""
        refreshAll()
    }

    func createPinboard(name: String, colorHex: String) {
        repository.createPinboard(name: name, colorHex: colorHex)
        refreshAll()
    }

    func update(pinboardID: UUID, name: String, colorHex: String) {
        repository.updatePinboard(id: pinboardID, name: name, colorHex: colorHex)
        refreshAll()
    }

    func delete(pinboardID: UUID) {
        let itemIDs = Set(
            repository.fetchItems(search: "", pinboardID: pinboardID, limit: .max).map(\.id)
        )
        repository.deletePinboard(id: pinboardID)
        settings.restoreToHistory(itemIDs)
        if selectedPinboardID == pinboardID {
            selectedPinboardID = nil
        }
        refreshAll()
    }

    func recordUse(itemID: UUID) {
        settings.restoreToHistory([itemID])
        repository.recordUse(itemID: itemID)
    }

    func reorder(pinboardID: UUID, to destinationIndex: Int) {
        repository.reorderPinboard(id: pinboardID, to: destinationIndex)
        refreshAll()
    }

    func reorder(itemID: UUID, in pinboardID: UUID, to destinationIndex: Int) {
        repository.reorderItem(id: itemID, in: pinboardID, to: destinationIndex)
        refreshItems()
        selectedItemID = itemID
        selectedItemIDs = [itemID]
    }

    func assign(itemID: UUID, to pinboardID: UUID?) {
        assign(itemIDs: [itemID], to: pinboardID)
    }

    func assign(itemIDs: Set<UUID>, to pinboardID: UUID?) {
        guard !itemIDs.isEmpty else { return }

        repository.assign(itemIDs: itemIDs, to: pinboardID)
        if pinboardID == nil {
            settings.restoreToHistory(itemIDs)
        }
        refreshItems()
    }

    func toggleFavorite(itemID: UUID) {
        repository.toggleFavorite(itemID: itemID)
        refreshItems()
    }

    func togglePinned(itemID: UUID) {
        repository.togglePinned(itemID: itemID)
        refreshItems()
    }

    func delete(itemID: UUID) {
        delete(itemIDs: [itemID])
    }

    func delete(itemIDs: Set<UUID>) {
        guard !itemIDs.isEmpty else { return }

        let deletedItems = items.filter { itemIDs.contains($0.id) }
        guard !deletedItems.isEmpty else { return }

        let hiddenFromHistoryItemIDs: Set<UUID>

        if selectedPinboardID == nil {
            let groupedItemIDs = Set(
                items.lazy
                    .filter { itemIDs.contains($0.id) && $0.pinboardID != nil }
                    .map(\.id)
            )
            hiddenFromHistoryItemIDs = groupedItemIDs
            settings.hideFromHistory(groupedItemIDs)
            repository.delete(itemIDs: itemIDs.subtracting(groupedItemIDs))
        } else {
            hiddenFromHistoryItemIDs = []
            repository.delete(itemIDs: itemIDs)
            settings.restoreToHistory(itemIDs)
        }

        deletionHistory.append(
            DeletedItems(
                items: deletedItems,
                hiddenFromHistoryItemIDs: hiddenFromHistoryItemIDs
            )
        )
        if deletionHistory.count > 20 {
            deletionHistory.removeFirst()
        }

        selectedItemID = nil
        selectedItemIDs.subtract(itemIDs)
        refreshItems(resetSelection: true)
    }

    @discardableResult
    func undoLastDeletion() -> Bool {
        guard let deletedItems = deletionHistory.popLast() else { return false }

        repository.restore(items: deletedItems.items)
        settings.restoreToHistory(deletedItems.hiddenFromHistoryItemIDs)
        refreshAll()

        let restoredItemIDs = Set(deletedItems.items.map(\.id))
        let visibleRestoredItemIDs = restoredItemIDs.intersection(Set(items.map(\.id)))
        if let firstVisibleRestoredItemID = items.first(where: { visibleRestoredItemIDs.contains($0.id) })?.id {
            selectedItemID = firstVisibleRestoredItemID
            selectedItemIDs = visibleRestoredItemIDs
        }
        return true
    }

    func selectedItemIDsForDeletion() -> Set<UUID> {
        selectedItemIDs.isEmpty ? (selectedItem.map { [$0.id] } ?? []) : selectedItemIDs
    }

    func updateTitle(itemID: UUID, title: String?) {
        repository.updateTitle(itemID: itemID, title: title)
        refreshItems()
    }

    func toggleCurrentAppExclusion() {
        guard let bundleID = NSWorkspace.shared.frontmostApplication?.bundleIdentifier else { return }
        settings.toggleExcluded(bundleID: bundleID)
    }

    func cleanupExpiredItems() {
        repository.cleanupItems(olderThan: retentionPolicy.cutoffDate)
        refreshItems()
    }

    func clearHistory() {
        let allItems = repository.fetchItems(search: "", pinboardID: nil, limit: .max)
        let groupedItemIDs = Set(allItems.filter { $0.pinboardID != nil }.map(\.id))
        settings.hideFromHistory(groupedItemIDs)
        repository.delete(itemIDs: Set(allItems.map(\.id)).subtracting(groupedItemIDs))
        refreshItems(resetSelection: true)
    }

    func handleCapturedItem(_ item: ClipboardItem?) {
        if let item {
            settings.restoreToHistory([item.id])
        }
        refreshAll()
    }

    func exportHistoryInteractively() {
        let panel = NSSavePanel()
        let copy = AppCopy(language: appLanguage)
        panel.title = copy.exportTitle
        panel.message = copy.exportMessage
        panel.canCreateDirectories = true
        panel.allowedContentTypes = [.json]
        panel.nameFieldStringValue = defaultExportFilename()

        guard panel.runModal() == .OK, let url = panel.url else { return }

        do {
            let summary = try repository.exportHistory(to: url)
            presentAlert(
                title: copy.exportComplete,
                message: "\(summary.message(language: appLanguage))\n\n\(copy.file):\n\(url.path)"
            )
        } catch {
            presentAlert(
                title: copy.exportFailed,
                message: localizedTransferError(error),
                style: .warning
            )
        }
    }

    func importHistoryInteractively() {
        let panel = NSOpenPanel()
        let copy = AppCopy(language: appLanguage)
        panel.title = copy.importTitle
        panel.message = copy.importMessage
        panel.allowsMultipleSelection = false
        panel.canChooseDirectories = false
        panel.allowedContentTypes = [.json]

        guard panel.runModal() == .OK, let url = panel.url else { return }

        do {
            let summary = try repository.importHistory(from: url)
            refreshAll(resetSelection: true)
            presentAlert(
                title: copy.importComplete,
                message: summary.message(language: appLanguage)
            )
        } catch {
            presentAlert(
                title: copy.importFailed,
                message: localizedTransferError(error),
                style: .warning
            )
        }
    }

    // MARK: - Backups

    func runScheduledBackupIfNeeded() {
        guard backupsEnabled, !isBackupRunning else { return }
        if let lastCheck = settings.lastBackupCheckAt,
           Date().timeIntervalSince(lastCheck) < backupInterval.seconds,
           lastBackupDate != nil {
            return
        }
        settings.lastBackupCheckAt = Date()
        createSnapshot(reason: .automatic)
    }

    /// Writes a snapshot in the background. Automatic snapshots are skipped
    /// when nothing changed since the newest one.
    func createSnapshot(reason: SnapshotReason, completion: ((Bool) -> Void)? = nil) {
        guard !isBackupRunning else {
            completion?(false)
            return
        }
        isBackupRunning = true

        let contents = repository.fetchSnapshotContents()
        let hidden = settings.hiddenHistoryItemIDs
        let store = snapshotStore
        let cutoff = backupRetention.cutoffDate

        backupQueue.async { [weak self] in
            let written = Self.writeSnapshot(
                store: store,
                contents: contents,
                hidden: hidden,
                reason: reason,
                skipWhenUnchanged: reason != .manual
            )
            store.prune(olderThan: cutoff)
            let newest = store.list().first?.createdAt

            DispatchQueue.main.async {
                guard let self else { return }
                self.isBackupRunning = false
                self.lastBackupDate = newest
                self.backupRevision = UUID()
                completion?(written)
            }
        }
    }

    func deleteSnapshot(_ summary: SnapshotSummary) {
        let store = snapshotStore
        backupQueue.sync {
            store.delete(summary)
        }
        lastBackupDate = store.list().first?.createdAt
        backupRevision = UUID()
    }

    /// Current state in snapshot form, for comparing with a backup.
    func currentSnapshotState() -> SnapshotState {
        let contents = repository.fetchSnapshotContents()
        let ids = Set(contents.items.map(\.id))
        return SnapshotState(
            items: contents.items.map { SnapshotItem(item: $0, attachmentKey: nil) },
            pinboards: contents.pinboards.map(SnapshotPinboard.init(pinboard:)),
            hiddenHistoryItemIDs: settings.hiddenHistoryItemIDs.intersection(ids)
        )
    }

    /// Replaces the whole state with a snapshot. A safety snapshot of the
    /// current state is written first.
    func revertToSnapshot(_ summary: SnapshotSummary) throws {
        let archive = try snapshotStore.load(summary)

        let contents = repository.fetchSnapshotContents()
        let hidden = settings.hiddenHistoryItemIDs
        let store = snapshotStore
        backupQueue.sync {
            _ = Self.writeSnapshot(store: store, contents: contents, hidden: hidden, reason: .preRevert, skipWhenUnchanged: true)
        }

        let items = archive.items.map { $0.asClipboardItem(attachmentPath: store.restoredAttachmentPath(for: $0)) }
        repository.replaceAll(items: items, pinboards: archive.pinboards.map(\.asPinboard))
        settings.hiddenHistoryItemIDs = Set(archive.hiddenHistoryItemIDs)
        deletionHistory.removeAll()
        finishBackupChange()
    }

    /// Brings back the given item versions, along with any group they need.
    func restoreSnapshotItems(_ items: [SnapshotItem], from state: SnapshotState) {
        guard !items.isEmpty else { return }

        let currentPinboardIDs = Set(repository.fetchPinboards().map(\.id))
        let neededPinboardIDs = Set(items.compactMap(\.pinboardID)).subtracting(currentPinboardIDs)
        let missingPinboards = state.pinboards.filter { neededPinboardIDs.contains($0.id) }
        repository.restore(pinboards: missingPinboards.map(\.asPinboard))

        repository.restore(items: items.map {
            $0.asClipboardItem(attachmentPath: snapshotStore.restoredAttachmentPath(for: $0))
        })

        let ids = Set(items.map(\.id))
        settings.restoreToHistory(ids.subtracting(state.hiddenHistoryItemIDs))
        settings.hideFromHistory(ids.intersection(state.hiddenHistoryItemIDs))
        finishBackupChange()
    }

    func removeItemsForBackup(_ itemIDs: Set<UUID>) {
        guard !itemIDs.isEmpty else { return }
        repository.delete(itemIDs: itemIDs)
        settings.restoreToHistory(itemIDs)
        finishBackupChange()
    }

    func restoreSnapshotPinboards(_ pinboards: [SnapshotPinboard]) {
        repository.restore(pinboards: pinboards.map(\.asPinboard))
        finishBackupChange()
    }

    func removePinboardsForBackup(_ pinboardIDs: Set<UUID>) {
        for id in pinboardIDs {
            repository.deletePinboard(id: id)
            if selectedPinboardID == id {
                selectedPinboardID = nil
            }
        }
        finishBackupChange()
    }

    private func finishBackupChange() {
        refreshAll(resetSelection: true)
        lastBackupDate = snapshotStore.list().first?.createdAt
        backupRevision = UUID()
    }

    private func pruneSnapshots() {
        let store = snapshotStore
        let cutoff = backupRetention.cutoffDate
        backupQueue.async { [weak self] in
            store.prune(olderThan: cutoff)
            let newest = store.list().first?.createdAt
            DispatchQueue.main.async {
                self?.lastBackupDate = newest
                self?.backupRevision = UUID()
            }
        }
    }

    nonisolated private static func writeSnapshot(
        store: SnapshotStore,
        contents: (items: [ClipboardItem], pinboards: [Pinboard]),
        hidden: Set<UUID>,
        reason: SnapshotReason,
        skipWhenUnchanged: Bool
    ) -> Bool {
        let ids = Set(contents.items.map(\.id))
        if skipWhenUnchanged, let latest = store.latest() {
            let current = SnapshotState(
                items: contents.items.map { SnapshotItem(item: $0, attachmentKey: nil) },
                pinboards: contents.pinboards.map(SnapshotPinboard.init(pinboard:)),
                hiddenHistoryItemIDs: hidden.intersection(ids)
            )
            if current.stateHash == latest.stateHash {
                return false
            }
        }

        do {
            try store.write(
                items: contents.items,
                pinboards: contents.pinboards,
                hiddenHistoryItemIDs: hidden,
                reason: reason
            )
            return true
        } catch {
            NSLog("Unable to write backup snapshot: \(error.localizedDescription)")
            return false
        }
    }

    func colorHex(for item: ClipboardItem) -> String {
        guard let pinboardID = item.pinboardID,
              let pinboard = pinboards.first(where: { $0.id == pinboardID }) else {
            return "#6EA7F7"
        }
        return pinboard.colorHex
    }

    func pinboardName(for item: ClipboardItem) -> String? {
        guard let pinboardID = item.pinboardID else { return nil }
        return pinboards.first(where: { $0.id == pinboardID })?.name
    }

    var selectedItem: ClipboardItem? {
        guard let selectedItemID else { return items.first }
        return items.first(where: { $0.id == selectedItemID }) ?? items.first
    }

    private func defaultExportFilename() -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = .current
        formatter.dateFormat = "yyyy-MM-dd-HH-mm-ss"
        return "paste-vlv-groups-\(formatter.string(from: Date())).json"
    }

    private func presentAlert(title: String, message: String, style: NSAlert.Style = .informational) {
        let alert = NSAlert()
        alert.alertStyle = style
        alert.messageText = title
        alert.informativeText = message
        alert.addButton(withTitle: "OK")
        alert.runModal()
    }

    private func localizedTransferError(_ error: Error) -> String {
        if let error = error as? ClipboardTransferError {
            return error.message(language: appLanguage)
        }
        return error.localizedDescription
    }
}
