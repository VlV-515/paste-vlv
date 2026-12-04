import SwiftUI

struct BackupHistoryView: View {
    @ObservedObject var state: BackupHistoryState
    @ObservedObject var appState: AppState

    init(state: BackupHistoryState) {
        self.state = state
        self.appState = state.appState
    }

    private var copy: AppCopy { AppCopy(language: appState.appLanguage) }

    var body: some View {
        HSplitView {
            timeline
                .frame(minWidth: 240, idealWidth: 270, maxWidth: 340)
            detail
                .frame(minWidth: 520, maxWidth: .infinity)
        }
        .frame(minWidth: 820, minHeight: 520)
        .onAppear { state.reload() }
    }

    // MARK: - Timeline

    private var timeline: some View {
        VStack(spacing: 0) {
            if state.summaries.isEmpty {
                VStack(spacing: 10) {
                    Image(systemName: "clock.arrow.circlepath")
                        .font(.system(size: 34))
                        .foregroundStyle(.secondary)
                    Text(copy.noBackupsYet)
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                List(selection: $state.selectedSnapshotID) {
                    ForEach(dayGroups, id: \.day) { group in
                        Section(header: Text(dayTitle(group.day))) {
                            ForEach(group.summaries) { summary in
                                TimelineRow(
                                    summary: summary,
                                    count: state.changeCounts[summary.id],
                                    language: appState.appLanguage
                                )
                                .tag(summary.id)
                            }
                        }
                    }
                }
                .listStyle(.sidebar)
            }

            Divider()

            VStack(alignment: .leading, spacing: 6) {
                Button(copy.backupNow) { state.backUpNow() }
                    .frame(maxWidth: .infinity)
                Text(copy.lastBackup(appState.lastBackupDate))
                    .font(.system(size: 11))
                    .foregroundStyle(.secondary)
            }
            .padding(10)
        }
    }

    private var dayGroups: [(day: Date, summaries: [SnapshotSummary])] {
        let calendar = Calendar.current
        let grouped = Dictionary(grouping: state.summaries) { calendar.startOfDay(for: $0.createdAt) }
        return grouped.keys.sorted(by: >).map { ($0, grouped[$0] ?? []) }
    }

    private func dayTitle(_ day: Date) -> String {
        let calendar = Calendar.current
        if calendar.isDateInToday(day) { return copy.today }
        if calendar.isDateInYesterday(day) { return copy.yesterday }
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: appState.appLanguage == .english ? "en_US" : "es_MX")
        formatter.setLocalizedDateFormatFromTemplate("EEEEdMMMM")
        return formatter.string(from: day)
    }

    // MARK: - Detail

    @ViewBuilder
    private var detail: some View {
        if let summary = state.selectedSummary {
            VStack(spacing: 0) {
                header(summary)
                Divider()
                diffContent
                Divider()
                footer
            }
        } else {
            Text(copy.selectBackup)
                .foregroundStyle(.secondary)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    private func header(_ summary: SnapshotSummary) -> some View {
        HStack(alignment: .center, spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text(BackupHistoryState.longDate(summary.createdAt, language: appState.appLanguage))
                    .font(.system(size: 15, weight: .semibold))
                Text(copy.backupReasonTitle(summary.reason))
                    .font(.system(size: 12))
                    .foregroundStyle(.secondary)
            }
            Spacer()
            Text(copy.compareWith)
                .font(.system(size: 12))
                .foregroundStyle(.secondary)
            Picker("", selection: $state.compareMode) {
                Text(copy.comparePrevious).tag(BackupHistoryState.CompareMode.previous)
                Text(copy.compareCurrent).tag(BackupHistoryState.CompareMode.current)
            }
            .labelsHidden()
            .pickerStyle(.segmented)
            .frame(width: 250)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
    }

    @ViewBuilder
    private var diffContent: some View {
        if state.isLoadingDiff && state.diff == nil {
            ProgressView(copy.loading)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else if let diff = state.diff {
            if diff.isEmpty {
                Text(copy.noChanges)
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                List {
                    if state.isFirstSnapshot && state.compareMode == .previous {
                        Text(copy.firstBackup)
                            .font(.system(size: 12))
                            .foregroundStyle(.secondary)
                    }
                    itemSection(
                        title: state.compareMode == .current ? copy.onlyInBackupSection : copy.addedSection,
                        key: "added",
                        items: diff.added,
                        symbol: "plus.circle.fill",
                        tint: .green
                    )
                    itemSection(
                        title: state.compareMode == .current ? copy.onlyNowSection : copy.removedSection,
                        key: "removed",
                        items: diff.removed,
                        symbol: state.compareMode == .current ? "sparkles" : "minus.circle.fill",
                        tint: state.compareMode == .current ? .blue : .red
                    )
                    modifiedSection(diff.modified)
                    pinboardSection(diff.pinboards)
                }
                .listStyle(.inset)
            }
        } else {
            Spacer()
        }
    }

    @ViewBuilder
    private func itemSection(title: String, key: String, items: [SnapshotItem], symbol: String, tint: Color) -> some View {
        if !items.isEmpty {
            Section(header: sectionHeader(title, count: items.count, rowIDs: items.map { BackupHistoryState.rowID(key, $0.id) })) {
                ForEach(items) { item in
                    let rowID = BackupHistoryState.rowID(key, item.id)
                    DiffItemRow(
                        item: item,
                        symbol: symbol,
                        tint: tint,
                        groupName: state.pinboardName(for: item.pinboardID),
                        detail: nil,
                        isSelected: state.selectedRowIDs.contains(rowID),
                        copy: copy
                    ) {
                        state.toggleRow(rowID)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private func modifiedSection(_ changes: [SnapshotItemChange]) -> some View {
        if !changes.isEmpty {
            Section(header: sectionHeader(copy.modifiedSection, count: changes.count, rowIDs: changes.map { BackupHistoryState.rowID("modified", $0.id) })) {
                ForEach(changes) { change in
                    let rowID = BackupHistoryState.rowID("modified", change.id)
                    DiffItemRow(
                        item: change.new,
                        symbol: "pencil.circle.fill",
                        tint: .orange,
                        groupName: state.pinboardName(for: change.new.pinboardID),
                        detail: changeDetail(change),
                        isSelected: state.selectedRowIDs.contains(rowID),
                        copy: copy
                    ) {
                        state.toggleRow(rowID)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private func pinboardSection(_ changes: [SnapshotPinboardChange]) -> some View {
        if !changes.isEmpty {
            Section(header: sectionHeader(copy.groupsSection, count: changes.count, rowIDs: changes.map { BackupHistoryState.rowID("pinboard", $0.id) })) {
                ForEach(changes) { change in
                    let rowID = BackupHistoryState.rowID("pinboard", change.id)
                    let pinboard = (change.new ?? change.old)!
                    Button {
                        state.toggleRow(rowID)
                    } label: {
                        HStack(spacing: 10) {
                            SelectionMark(isSelected: state.selectedRowIDs.contains(rowID))
                            Circle()
                                .fill(Color(hex: pinboard.colorHex))
                                .frame(width: 10, height: 10)
                            Text(pinboardTitle(change))
                                .lineLimit(1)
                            Spacer()
                            Text(copy.pinboardChangeTitle(change.kind))
                                .font(.system(size: 11))
                                .foregroundStyle(.secondary)
                        }
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }

    private func sectionHeader(_ title: String, count: Int, rowIDs: [String]) -> some View {
        HStack {
            Text("\(title) (\(count))")
            Spacer()
            Button(Set(rowIDs).isSubset(of: state.selectedRowIDs) ? "−" : "+") {
                if Set(rowIDs).isSubset(of: state.selectedRowIDs) {
                    state.selectedRowIDs.subtract(rowIDs)
                } else {
                    state.selectedRowIDs.formUnion(rowIDs)
                }
            }
            .buttonStyle(.borderless)
            .help(copy.restoreSelected)
        }
    }

    private func changeDetail(_ change: SnapshotItemChange) -> String {
        var parts: [String] = []
        for field in change.fields {
            switch field {
            case .title:
                parts.append("\(copy.snapshotFieldTitle(field)): \(change.old.customTitle ?? copy.noTitle) → \(change.new.customTitle ?? copy.noTitle)")
            case .group:
                let old = state.pinboardName(for: change.old.pinboardID) ?? copy.noGroup
                let new = state.pinboardName(for: change.new.pinboardID) ?? copy.noGroup
                parts.append("\(copy.snapshotFieldTitle(field)): \(old) → \(new)")
            case .favorite:
                parts.append("\(copy.snapshotFieldTitle(field)): \(change.new.isFavorite ? "✓" : "✗")")
            case .pinned:
                parts.append("\(copy.snapshotFieldTitle(field)): \(change.new.isPinned ? "✓" : "✗")")
            case .history:
                let visible = !state.targetState.hiddenHistoryItemIDs.contains(change.id)
                parts.append("\(copy.snapshotFieldTitle(field)): \(visible ? "✓" : "✗")")
            case .content, .order:
                parts.append(copy.snapshotFieldTitle(field))
            }
        }
        return parts.joined(separator: " · ")
    }

    private func pinboardTitle(_ change: SnapshotPinboardChange) -> String {
        if change.kind == .modified, let old = change.old, let new = change.new, old.name != new.name {
            return "\(old.name) → \(new.name)"
        }
        return (change.new ?? change.old)?.name ?? ""
    }

    private var footer: some View {
        HStack(spacing: 10) {
            Button(copy.deleteBackup, role: .destructive) {
                state.deleteSelectedSnapshot()
            }
            Spacer()
            Button(copy.revertAll) {
                state.revertAll()
            }
            Button(copy.restoreSelected) {
                state.applySelectedRows()
            }
            .keyboardShortcut(.defaultAction)
            .disabled(state.selectedRowIDs.isEmpty)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 10)
    }
}

private struct TimelineRow: View {
    let summary: SnapshotSummary
    let count: SnapshotChangeCount?
    let language: AppLanguage

    private var copy: AppCopy { AppCopy(language: language) }

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: icon)
                .foregroundStyle(summary.reason == .preRevert ? .orange : .secondary)
                .frame(width: 16)
            VStack(alignment: .leading, spacing: 2) {
                Text(summary.createdAt, style: .time)
                    .font(.system(size: 13, weight: .medium))
                Text(copy.backupReasonTitle(summary.reason))
                    .font(.system(size: 10))
                    .foregroundStyle(.secondary)
            }
            Spacer()
            if let count {
                HStack(spacing: 4) {
                    if count.added > 0 { Text("+\(count.added)").foregroundStyle(.green) }
                    if count.removed > 0 { Text("−\(count.removed)").foregroundStyle(.red) }
                    if count.modified > 0 { Text("~\(count.modified)").foregroundStyle(.orange) }
                }
                .font(.system(size: 11, weight: .semibold, design: .rounded))
            }
        }
        .padding(.vertical, 2)
    }

    private var icon: String {
        switch summary.reason {
        case .automatic: return "clock"
        case .manual: return "hand.tap"
        case .preRevert: return "shield.lefthalf.filled"
        }
    }
}

private struct DiffItemRow: View {
    let item: SnapshotItem
    let symbol: String
    let tint: Color
    let groupName: String?
    let detail: String?
    let isSelected: Bool
    let copy: AppCopy
    let onToggle: () -> Void

    var body: some View {
        Button(action: onToggle) {
            HStack(alignment: .top, spacing: 10) {
                SelectionMark(isSelected: isSelected)
                    .padding(.top, 2)
                Image(systemName: symbol)
                    .foregroundStyle(tint)
                    .padding(.top, 2)
                Image(systemName: kindSymbol)
                    .foregroundStyle(.secondary)
                    .frame(width: 16)
                    .padding(.top, 2)
                VStack(alignment: .leading, spacing: 3) {
                    Text(item.displayTitle.trimmingCharacters(in: .whitespacesAndNewlines))
                        .lineLimit(2)
                    HStack(spacing: 6) {
                        Text(copy.clipboardKindTitle(item.kind))
                        if let groupName {
                            Text("· \(groupName)")
                        }
                        if item.isFavorite { Image(systemName: "star.fill") }
                        if item.isPinned { Image(systemName: "pin.fill") }
                    }
                    .font(.system(size: 11))
                    .foregroundStyle(.secondary)
                    if let detail {
                        Text(detail)
                            .font(.system(size: 11))
                            .foregroundStyle(.orange)
                            .lineLimit(2)
                    }
                }
                Spacer()
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .padding(.vertical, 2)
    }

    private var kindSymbol: String {
        switch item.kind {
        case .text: return "doc.text"
        case .link: return "link"
        case .image: return "photo"
        case .file: return "doc"
        }
    }
}

private struct SelectionMark: View {
    let isSelected: Bool

    var body: some View {
        Image(systemName: isSelected ? "checkmark.square.fill" : "square")
            .foregroundStyle(isSelected ? Color.accentColor : .secondary)
    }
}
