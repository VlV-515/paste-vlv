import Foundation

enum SnapshotDiffer {
    /// Changes needed to go from `base` to `target`.
    /// `added` exists only in target, `removed` exists only in base.
    static func diff(from base: SnapshotState, to target: SnapshotState) -> SnapshotDiff {
        var diff = SnapshotDiff()

        let baseItems = Dictionary(base.items.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        let targetItems = Dictionary(target.items.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })

        for item in target.items where baseItems[item.id] == nil {
            diff.added.append(item)
        }

        for item in base.items where targetItems[item.id] == nil {
            diff.removed.append(item)
        }

        for item in target.items {
            guard let old = baseItems[item.id] else { continue }
            let fields = changedFields(
                old: old,
                new: item,
                oldHidden: base.hiddenHistoryItemIDs.contains(item.id),
                newHidden: target.hiddenHistoryItemIDs.contains(item.id)
            )
            if !fields.isEmpty {
                diff.modified.append(SnapshotItemChange(old: old, new: item, fields: fields))
            }
        }

        let basePinboards = Dictionary(base.pinboards.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        let targetPinboards = Dictionary(target.pinboards.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })

        for pinboard in target.pinboards {
            if let old = basePinboards[pinboard.id] {
                if old.name != pinboard.name || old.colorHex != pinboard.colorHex || old.sortOrder != pinboard.sortOrder {
                    diff.pinboards.append(SnapshotPinboardChange(kind: .modified, old: old, new: pinboard))
                }
            } else {
                diff.pinboards.append(SnapshotPinboardChange(kind: .added, old: nil, new: pinboard))
            }
        }

        for pinboard in base.pinboards where targetPinboards[pinboard.id] == nil {
            diff.pinboards.append(SnapshotPinboardChange(kind: .removed, old: pinboard, new: nil))
        }

        let byRecency: (SnapshotItem, SnapshotItem) -> Bool = { $0.lastUsedAt > $1.lastUsedAt }
        diff.added.sort(by: byRecency)
        diff.removed.sort(by: byRecency)
        diff.modified.sort { byRecency($0.new, $1.new) }
        return diff
    }

    private static func changedFields(
        old: SnapshotItem,
        new: SnapshotItem,
        oldHidden: Bool,
        newHidden: Bool
    ) -> [SnapshotField] {
        var fields: [SnapshotField] = []
        if old.customTitle != new.customTitle { fields.append(.title) }
        if old.contentHash != new.contentHash || old.kind != new.kind { fields.append(.content) }
        if old.pinboardID != new.pinboardID { fields.append(.group) }
        if old.isFavorite != new.isFavorite { fields.append(.favorite) }
        if old.isPinned != new.isPinned { fields.append(.pinned) }
        if old.pinboardID == new.pinboardID, old.sortOrder != new.sortOrder, new.pinboardID != nil {
            fields.append(.order)
        }
        if oldHidden != newHidden { fields.append(.history) }
        return fields
    }
}
