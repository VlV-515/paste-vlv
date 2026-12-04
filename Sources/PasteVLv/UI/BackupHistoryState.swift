import AppKit
import Combine
import Foundation

struct SnapshotChangeCount: Equatable {
    let added: Int
    let removed: Int
    let modified: Int
    let isFirst: Bool
}

/// What applying a selected diff row does.
enum BackupRowAction: Equatable {
    case restoreItem(SnapshotItem)
    case removeItem(UUID)
    case restorePinboard(SnapshotPinboard)
    case removePinboard(UUID)
}

@MainActor
final class BackupHistoryState: ObservableObject {
    enum ViewMode: String, Hashable {
        case list
        case grid
    }

    enum CompareMode: Hashable {
        case previous
        case current
    }

    @Published private(set) var summaries: [SnapshotSummary] = []
    @Published private(set) var changeCounts: [UUID: SnapshotChangeCount] = [:]
    @Published var selectedSnapshotID: UUID? {
        didSet {
            guard oldValue != selectedSnapshotID else { return }
            selectedRowIDs = []
            loadDiff()
        }
    }
    @Published var compareMode: CompareMode = .previous {
        didSet {
            guard oldValue != compareMode else { return }
            selectedRowIDs = []
            loadDiff()
        }
    }
    @Published private(set) var diff: SnapshotDiff?
    @Published private(set) var isLoadingDiff = false
    @Published var selectedRowIDs: Set<String> = []
    @Published var searchText = ""
    @Published var viewMode: ViewMode = ViewMode(rawValue: UserDefaults.standard.string(forKey: "backupHistoryViewMode") ?? "") ?? .list {
        didSet { UserDefaults.standard.set(viewMode.rawValue, forKey: "backupHistoryViewMode") }
    }

    /// State of the selected snapshot and the state it is compared against.
    private(set) var targetState: SnapshotState = .empty
    private(set) var baseState: SnapshotState = .empty
    private(set) var isFirstSnapshot = false

    let appState: AppState
    private var cancellables = Set<AnyCancellable>()
    private var countsTask: Task<Void, Never>?
    private var diffTask: Task<Void, Never>?

    init(appState: AppState) {
        self.appState = appState
        appState.$backupRevision
            .dropFirst()
            .sink { [weak self] _ in
                Task { @MainActor in self?.reload() }
            }
            .store(in: &cancellables)
    }

    var copy: AppCopy { AppCopy(language: appState.appLanguage) }

    var selectedSummary: SnapshotSummary? {
        summaries.first { $0.id == selectedSnapshotID }
    }

    func reload() {
        let store = appState.snapshotStore
        summaries = store.list()

        if selectedSnapshotID == nil || !summaries.contains(where: { $0.id == selectedSnapshotID }) {
            selectedSnapshotID = summaries.first?.id
        } else {
            loadDiff()
        }

        let ordered = Array(summaries.reversed())
        countsTask?.cancel()
        countsTask = Task.detached(priority: .utility) { [weak self] in
            var counts: [UUID: SnapshotChangeCount] = [:]
            var previous: SnapshotState?
            for summary in ordered {
                if Task.isCancelled { return }
                guard let state = try? store.load(summary).state else { continue }
                let diff = SnapshotDiffer.diff(from: previous ?? .empty, to: state)
                counts[summary.id] = SnapshotChangeCount(
                    added: diff.added.count,
                    removed: diff.removed.count,
                    modified: diff.modified.count + diff.pinboards.count,
                    isFirst: previous == nil
                )
                previous = state
            }
            let finalCounts = counts
            await MainActor.run { [weak self] in
                self?.changeCounts = finalCounts
            }
        }
    }

    // MARK: - Diff

    private func loadDiff() {
        diffTask?.cancel()
        guard let summary = selectedSummary else {
            diff = nil
            return
        }

        isLoadingDiff = true
        let store = appState.snapshotStore
        let mode = compareMode
        let previousSummary = summaries.firstIndex(of: summary).flatMap { index in
            summaries.indices.contains(index + 1) ? summaries[index + 1] : nil
        }
        let currentState = mode == .current ? appState.currentSnapshotState() : nil

        diffTask = Task.detached(priority: .userInitiated) { [weak self] in
            let target = (try? store.load(summary).state) ?? .empty
            let base: SnapshotState
            let isFirst: Bool
            if let currentState {
                base = currentState
                isFirst = false
            } else if let previousSummary, let previous = try? store.load(previousSummary).state {
                base = previous
                isFirst = false
            } else {
                base = .empty
                isFirst = true
            }
            let diff = SnapshotDiffer.diff(from: base, to: target)
            if Task.isCancelled { return }

            await MainActor.run { [weak self] in
                guard let self, self.selectedSnapshotID == summary.id, self.compareMode == mode else { return }
                self.targetState = target
                self.baseState = base
                self.isFirstSnapshot = isFirst
                self.diff = diff
                self.isLoadingDiff = false
            }
        }
    }

    // MARK: - Row actions

    static func rowID(_ section: String, _ id: UUID) -> String {
        "\(section)-\(id.uuidString)"
    }

    /// Action for a row. In "previous" mode everything brings back a version
    /// (deleted rows bring back the older one). In "current" mode rows make the
    /// present match the backup, so items that are new since are removed.
    func action(section: String, item: SnapshotItem) -> BackupRowAction {
        switch (compareMode, section) {
        case (.current, "removed"):
            return .removeItem(item.id)
        default:
            return .restoreItem(item)
        }
    }

    func action(for change: SnapshotPinboardChange) -> BackupRowAction {
        switch (compareMode, change.kind) {
        case (.current, .removed):
            return .removePinboard(change.old!.id)
        case (.previous, .removed):
            return .restorePinboard(change.old!)
        default:
            return .restorePinboard(change.new!)
        }
    }

    func toggleRow(_ rowID: String) {
        if selectedRowIDs.contains(rowID) {
            selectedRowIDs.remove(rowID)
        } else {
            selectedRowIDs.insert(rowID)
        }
    }

    func applySelectedRows() {
        guard let diff else { return }

        var restoreItems: [SnapshotItem] = []
        var removeItemIDs = Set<UUID>()
        var restorePinboards: [SnapshotPinboard] = []
        var removePinboardIDs = Set<UUID>()

        func collect(_ action: BackupRowAction) {
            switch action {
            case let .restoreItem(item): restoreItems.append(item)
            case let .removeItem(id): removeItemIDs.insert(id)
            case let .restorePinboard(pinboard): restorePinboards.append(pinboard)
            case let .removePinboard(id): removePinboardIDs.insert(id)
            }
        }

        for item in diff.added where selectedRowIDs.contains(Self.rowID("added", item.id)) {
            collect(action(section: "added", item: item))
        }
        for item in diff.removed where selectedRowIDs.contains(Self.rowID("removed", item.id)) {
            collect(action(section: "removed", item: item))
        }
        for change in diff.modified where selectedRowIDs.contains(Self.rowID("modified", change.id)) {
            collect(action(section: "modified", item: change.new))
        }
        for change in diff.pinboards where selectedRowIDs.contains(Self.rowID("pinboard", change.id)) {
            collect(action(for: change))
        }

        // Pinboards first so restored items find their group.
        let pinboardSource = SnapshotState(
            items: [],
            pinboards: targetState.pinboards + baseState.pinboards,
            hiddenHistoryItemIDs: compareMode == .previous
                ? targetState.hiddenHistoryItemIDs.union(baseState.hiddenHistoryItemIDs.subtracting(Set(targetState.items.map(\.id))))
                : targetState.hiddenHistoryItemIDs
        )
        if !restorePinboards.isEmpty {
            appState.restoreSnapshotPinboards(restorePinboards)
        }
        if !restoreItems.isEmpty {
            appState.restoreSnapshotItems(restoreItems, from: pinboardSource)
        }
        if !removeItemIDs.isEmpty {
            appState.removeItemsForBackup(removeItemIDs)
        }
        if !removePinboardIDs.isEmpty {
            appState.removePinboardsForBackup(removePinboardIDs)
        }
        selectedRowIDs = []
    }

    func revertAll() {
        guard let summary = selectedSummary else { return }

        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = copy.revertConfirmationTitle
        alert.informativeText = copy.revertConfirmationMessage(Self.longDate(summary.createdAt, language: appState.appLanguage))
        alert.addButton(withTitle: copy.revertConfirmationButton)
        alert.addButton(withTitle: copy.cancel)
        guard alert.runModal() == .alertFirstButtonReturn else { return }

        do {
            try appState.revertToSnapshot(summary)
        } catch {
            let failure = NSAlert()
            failure.alertStyle = .warning
            failure.messageText = copy.revertFailed
            failure.informativeText = error.localizedDescription
            failure.addButton(withTitle: "OK")
            failure.runModal()
        }
    }

    func deleteSelectedSnapshot() {
        guard let summary = selectedSummary else { return }

        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = copy.deleteBackupConfirmationTitle
        alert.informativeText = copy.deleteBackupConfirmationMessage
        alert.addButton(withTitle: copy.delete)
        alert.addButton(withTitle: copy.cancel)
        guard alert.runModal() == .alertFirstButtonReturn else { return }

        selectedSnapshotID = nil
        appState.deleteSnapshot(summary)
    }

    func backUpNow() {
        appState.createSnapshot(reason: .manual)
    }

    // MARK: - Search

    /// Diff narrowed to rows matching the search text.
    var filteredDiff: SnapshotDiff? {
        guard let diff else { return nil }
        let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else { return diff }

        func matches(_ item: SnapshotItem) -> Bool {
            [
                item.customTitle,
                item.preview,
                item.searchableText,
                item.text,
                item.urlString,
                item.filePath,
                item.sourceAppName,
                pinboardName(for: item.pinboardID)
            ]
            .contains { $0?.localizedCaseInsensitiveContains(query) == true }
        }

        return SnapshotDiff(
            added: diff.added.filter(matches),
            removed: diff.removed.filter(matches),
            modified: diff.modified.filter { matches($0.new) || matches($0.old) },
            pinboards: diff.pinboards.filter { change in
                [change.old?.name, change.new?.name].contains { $0?.localizedCaseInsensitiveContains(query) == true }
            }
        )
    }

    // MARK: - Display helpers

    func pinboard(for id: UUID?) -> SnapshotPinboard? {
        guard let id else { return nil }
        return (targetState.pinboards + baseState.pinboards + appState.pinboards.map(SnapshotPinboard.init(pinboard:)))
            .first { $0.id == id }
    }

    func pinboardName(for id: UUID?) -> String? {
        pinboard(for: id)?.name
    }

    /// Item ready for the card preview: images point at the backup copy when
    /// the original attachment is gone.
    func displayItem(_ item: SnapshotItem) -> ClipboardItem {
        guard item.kind == .image,
              let path = item.attachmentPath,
              !FileManager.default.fileExists(atPath: path),
              let key = item.attachmentKey,
              let blob = appState.snapshotStore.blobPath(forKey: key) else {
            return item.asClipboardItem()
        }
        return item.asClipboardItem(attachmentPath: blob)
    }

    static func longDate(_ date: Date, language: AppLanguage) -> String {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: language == .english ? "en_US" : "es_MX")
        formatter.dateStyle = .long
        formatter.timeStyle = .short
        return formatter.string(from: date)
    }
}
