import Foundation

/// Stores automatic backups on disk.
///
/// Layout under `Application Support/PasteVLv/Snapshots`:
/// - `snapshots/<epoch>-<reason>-<uuid>.json`: one full state per snapshot.
/// - `blobs/<contentHash>.<ext>`: image attachments shared between snapshots.
///
/// The store holds no mutable state; callers serialize writes.
final class SnapshotStore: @unchecked Sendable {
    let rootURL: URL
    let snapshotsURL: URL
    let blobsURL: URL

    init(rootURL: URL = PersistenceController.applicationSupportURL.appendingPathComponent("Snapshots", isDirectory: true)) {
        self.rootURL = rootURL
        snapshotsURL = rootURL.appendingPathComponent("snapshots", isDirectory: true)
        blobsURL = rootURL.appendingPathComponent("blobs", isDirectory: true)
    }

    // MARK: - Listing

    /// Snapshots sorted newest first.
    func list() -> [SnapshotSummary] {
        let urls = (try? FileManager.default.contentsOfDirectory(
            at: snapshotsURL,
            includingPropertiesForKeys: nil,
            options: [.skipsHiddenFiles]
        )) ?? []

        return urls
            .compactMap(Self.summary(for:))
            .sorted { $0.createdAt > $1.createdAt }
    }

    func load(_ summary: SnapshotSummary) throws -> SnapshotArchive {
        let data = try Data(contentsOf: summary.fileURL)
        return try Self.decoder.decode(SnapshotArchive.self, from: data)
    }

    func latest() -> SnapshotArchive? {
        guard let summary = list().first else { return nil }
        return try? load(summary)
    }

    // MARK: - Writing

    /// Writes a snapshot of the given items. Image attachments are linked into
    /// the blob store so they survive deletion from `Attachments/`.
    @discardableResult
    func write(
        items: [ClipboardItem],
        pinboards: [Pinboard],
        hiddenHistoryItemIDs: Set<UUID>,
        reason: SnapshotReason,
        date: Date = Date()
    ) throws -> SnapshotSummary {
        try ensureDirectories()

        let snapshotItems = items.map { item in
            SnapshotItem(item: item, attachmentKey: storeBlob(for: item))
        }
        let state = SnapshotState(
            items: snapshotItems,
            pinboards: pinboards.map(SnapshotPinboard.init(pinboard:)),
            hiddenHistoryItemIDs: hiddenHistoryItemIDs.intersection(Set(items.map(\.id)))
        )
        let archive = SnapshotArchive(
            version: SnapshotArchive.currentVersion,
            id: UUID(),
            createdAt: date,
            reason: reason,
            stateHash: state.stateHash,
            pinboards: state.pinboards,
            items: state.items,
            hiddenHistoryItemIDs: Array(state.hiddenHistoryItemIDs)
        )

        let fileName = "\(Int(date.timeIntervalSince1970))-\(reason.rawValue)-\(archive.id.uuidString).json"
        let url = snapshotsURL.appendingPathComponent(fileName)
        try Self.encoder.encode(archive).write(to: url, options: .atomic)
        return SnapshotSummary(id: archive.id, createdAt: date, reason: reason, fileURL: url)
    }

    func delete(_ summary: SnapshotSummary) {
        try? FileManager.default.removeItem(at: summary.fileURL)
        collectUnusedBlobs()
    }

    /// Removes snapshots older than `date` and blobs no snapshot references.
    func prune(olderThan date: Date) {
        for summary in list() where summary.createdAt < date {
            try? FileManager.default.removeItem(at: summary.fileURL)
        }
        collectUnusedBlobs()
    }

    // MARK: - Attachments

    /// Fast lookup for the usual `.tiff` blob, falling back to a directory scan.
    func blobPath(forKey key: String) -> String? {
        let tiff = blobsURL.appendingPathComponent("\(key).tiff").path
        if FileManager.default.fileExists(atPath: tiff) {
            return tiff
        }
        return blobURL(forKey: key)?.path
    }

    func blobURL(forKey key: String) -> URL? {
        let urls = (try? FileManager.default.contentsOfDirectory(at: blobsURL, includingPropertiesForKeys: nil)) ?? []
        return urls.first { $0.deletingPathExtension().lastPathComponent == key }
    }

    /// Returns an attachment path usable by a restored item. When the original
    /// file is gone, the blob is copied back into `Attachments/`.
    func restoredAttachmentPath(for item: SnapshotItem) -> String? {
        guard let originalPath = item.attachmentPath else { return nil }
        if FileManager.default.fileExists(atPath: originalPath) {
            return originalPath
        }

        guard let key = item.attachmentKey, let blob = blobURL(forKey: key) else {
            return originalPath
        }

        let destination = PersistenceController.attachmentsURL
            .appendingPathComponent("\(UUID().uuidString).\(blob.pathExtension.isEmpty ? "tiff" : blob.pathExtension)")
        do {
            try FileManager.default.copyItem(at: blob, to: destination)
            return destination.path
        } catch {
            NSLog("Unable to restore snapshot attachment: \(error.localizedDescription)")
            return originalPath
        }
    }

    private func storeBlob(for item: ClipboardItem) -> String? {
        guard item.kind == .image, let path = item.attachmentPath else { return nil }
        let source = URL(fileURLWithPath: path)
        let key = item.contentHash
        let ext = source.pathExtension.isEmpty ? "tiff" : source.pathExtension
        let destination = blobsURL.appendingPathComponent("\(key).\(ext)")

        if FileManager.default.fileExists(atPath: destination.path) {
            return key
        }
        guard FileManager.default.fileExists(atPath: source.path) else {
            return blobURL(forKey: key) == nil ? nil : key
        }

        do {
            try FileManager.default.linkItem(at: source, to: destination)
        } catch {
            do {
                try FileManager.default.copyItem(at: source, to: destination)
            } catch {
                NSLog("Unable to store snapshot attachment: \(error.localizedDescription)")
                return nil
            }
        }
        return key
    }

    private func collectUnusedBlobs() {
        var usedKeys = Set<String>()
        for summary in list() {
            guard let archive = try? load(summary) else { continue }
            archive.items.compactMap(\.attachmentKey).forEach { usedKeys.insert($0) }
        }

        let blobs = (try? FileManager.default.contentsOfDirectory(at: blobsURL, includingPropertiesForKeys: nil)) ?? []
        for blob in blobs where !usedKeys.contains(blob.deletingPathExtension().lastPathComponent) {
            try? FileManager.default.removeItem(at: blob)
        }
    }

    private func ensureDirectories() throws {
        try FileManager.default.createDirectory(at: snapshotsURL, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: blobsURL, withIntermediateDirectories: true)
    }

    // MARK: - Coding

    private static func summary(for url: URL) -> SnapshotSummary? {
        guard url.pathExtension == "json" else { return nil }
        let parts = url.deletingPathExtension().lastPathComponent.split(separator: "-", maxSplits: 2)
        guard parts.count == 3,
              let epoch = TimeInterval(parts[0]),
              let reason = SnapshotReason(rawValue: String(parts[1])),
              let id = UUID(uuidString: String(parts[2])) else {
            return nil
        }
        return SnapshotSummary(
            id: id,
            createdAt: Date(timeIntervalSince1970: epoch),
            reason: reason,
            fileURL: url
        )
    }

    private static let encoder: JSONEncoder = {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .millisecondsSince1970
        encoder.outputFormatting = [.sortedKeys]
        return encoder
    }()

    private static let decoder: JSONDecoder = {
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .millisecondsSince1970
        return decoder
    }()
}
