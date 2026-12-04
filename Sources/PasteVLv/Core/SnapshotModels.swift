import CryptoKit
import Foundation

enum SnapshotReason: String, Codable, CaseIterable {
    case automatic
    case manual
    case preRevert
}

struct SnapshotItem: Codable, Equatable, Identifiable {
    let id: UUID
    let kind: ClipboardKind
    let customTitle: String?
    let preview: String
    let searchableText: String
    let text: String?
    let urlString: String?
    let filePath: String?
    let attachmentPath: String?
    let attachmentKey: String?
    let sourceAppName: String?
    let sourceAppBundleID: String?
    let createdAt: Date
    let lastUsedAt: Date
    let contentHash: String
    let isFavorite: Bool
    let isPinned: Bool
    let pinboardID: UUID?
    let sortOrder: Int32

    init(item: ClipboardItem, attachmentKey: String?) {
        id = item.id
        kind = item.kind
        customTitle = item.customTitle
        preview = item.preview
        searchableText = item.searchableText
        text = item.text
        urlString = item.urlString
        filePath = item.filePath
        attachmentPath = item.attachmentPath
        self.attachmentKey = attachmentKey
        sourceAppName = item.sourceAppName
        sourceAppBundleID = item.sourceAppBundleID
        createdAt = item.createdAt
        lastUsedAt = item.lastUsedAt
        contentHash = item.contentHash
        isFavorite = item.isFavorite
        isPinned = item.isPinned
        pinboardID = item.pinboardID
        sortOrder = item.sortOrder
    }

    func asClipboardItem(attachmentPath overridePath: String? = nil) -> ClipboardItem {
        ClipboardItem(
            id: id,
            kind: kind,
            customTitle: customTitle,
            preview: preview,
            searchableText: searchableText,
            text: text,
            urlString: urlString,
            filePath: filePath,
            attachmentPath: overridePath ?? attachmentPath,
            sourceAppName: sourceAppName,
            sourceAppBundleID: sourceAppBundleID,
            createdAt: createdAt,
            lastUsedAt: lastUsedAt,
            contentHash: contentHash,
            isFavorite: isFavorite,
            isPinned: isPinned,
            pinboardID: pinboardID,
            sortOrder: sortOrder
        )
    }

    var displayTitle: String {
        if let customTitle, !customTitle.isEmpty {
            return customTitle
        }
        return preview
    }
}

struct SnapshotPinboard: Codable, Equatable, Identifiable {
    let id: UUID
    let name: String
    let colorHex: String
    let sortOrder: Int16
    let createdAt: Date

    init(pinboard: Pinboard) {
        id = pinboard.id
        name = pinboard.name
        colorHex = pinboard.colorHex
        sortOrder = pinboard.sortOrder
        createdAt = pinboard.createdAt
    }

    var asPinboard: Pinboard {
        Pinboard(id: id, name: name, colorHex: colorHex, sortOrder: sortOrder, createdAt: createdAt)
    }
}

/// Full clipboard state captured by a snapshot.
struct SnapshotState: Equatable {
    var items: [SnapshotItem]
    var pinboards: [SnapshotPinboard]
    var hiddenHistoryItemIDs: Set<UUID>

    static let empty = SnapshotState(items: [], pinboards: [], hiddenHistoryItemIDs: [])

    /// Hash of the meaningful state. Usage dates are left out so pasting or
    /// re-copying an existing item does not create a new snapshot on its own.
    var stateHash: String {
        var hasher = SHA256()
        func feed(_ value: String) {
            hasher.update(data: Data(value.utf8))
            hasher.update(data: Data([0]))
        }

        for pinboard in pinboards.sorted(by: { $0.id.uuidString < $1.id.uuidString }) {
            feed("P")
            feed(pinboard.id.uuidString)
            feed(pinboard.name)
            feed(pinboard.colorHex)
            feed(String(pinboard.sortOrder))
        }

        for item in items.sorted(by: { $0.id.uuidString < $1.id.uuidString }) {
            feed("I")
            feed(item.id.uuidString)
            feed(item.kind.rawValue)
            feed(item.customTitle ?? "")
            feed(item.contentHash)
            feed(item.isFavorite ? "1" : "0")
            feed(item.isPinned ? "1" : "0")
            feed(item.pinboardID?.uuidString ?? "")
            feed(String(item.sortOrder))
            feed(hiddenHistoryItemIDs.contains(item.id) ? "1" : "0")
        }

        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }
}

struct SnapshotArchive: Codable {
    static let currentVersion = 1

    let version: Int
    let id: UUID
    let createdAt: Date
    let reason: SnapshotReason
    let stateHash: String
    let pinboards: [SnapshotPinboard]
    let items: [SnapshotItem]
    let hiddenHistoryItemIDs: [UUID]

    var state: SnapshotState {
        SnapshotState(items: items, pinboards: pinboards, hiddenHistoryItemIDs: Set(hiddenHistoryItemIDs))
    }
}

struct SnapshotSummary: Identifiable, Equatable, Hashable {
    let id: UUID
    let createdAt: Date
    let reason: SnapshotReason
    let fileURL: URL
}

enum SnapshotField: String, CaseIterable {
    case title
    case content
    case group
    case favorite
    case pinned
    case order
    case history
}

struct SnapshotItemChange: Identifiable, Equatable {
    var id: UUID { new.id }
    let old: SnapshotItem
    let new: SnapshotItem
    let fields: [SnapshotField]
}

enum SnapshotPinboardChangeKind: Equatable {
    case added
    case removed
    case modified
}

struct SnapshotPinboardChange: Identifiable, Equatable {
    var id: UUID { (new ?? old)!.id }
    let kind: SnapshotPinboardChangeKind
    let old: SnapshotPinboard?
    let new: SnapshotPinboard?
}

struct SnapshotDiff: Equatable {
    var added: [SnapshotItem] = []
    var removed: [SnapshotItem] = []
    var modified: [SnapshotItemChange] = []
    var pinboards: [SnapshotPinboardChange] = []

    var isEmpty: Bool {
        added.isEmpty && removed.isEmpty && modified.isEmpty && pinboards.isEmpty
    }

    var changeCount: Int {
        added.count + removed.count + modified.count + pinboards.count
    }
}
