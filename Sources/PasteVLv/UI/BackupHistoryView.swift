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
                toolbar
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

    private var toolbar: some View {
        HStack(spacing: 10) {
            HStack(spacing: 6) {
                Image(systemName: "magnifyingglass")
                    .foregroundStyle(.secondary)
                TextField(copy.searchBackup, text: $state.searchText)
                    .textFieldStyle(.plain)
                if !state.searchText.isEmpty {
                    Button {
                        state.searchText = ""
                    } label: {
                        Image(systemName: "xmark.circle.fill")
                            .foregroundStyle(.secondary)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.horizontal, 8)
            .frame(height: 26)
            .background(Color(nsColor: .textBackgroundColor).opacity(0.6))
            .clipShape(RoundedRectangle(cornerRadius: 6, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 6, style: .continuous)
                    .stroke(Color(nsColor: .separatorColor), lineWidth: 1)
            )

            Picker("", selection: $state.viewMode) {
                Image(systemName: "list.bullet")
                    .help(copy.listView)
                    .tag(BackupHistoryState.ViewMode.list)
                Image(systemName: "square.grid.2x2")
                    .help(copy.gridView)
                    .tag(BackupHistoryState.ViewMode.grid)
            }
            .labelsHidden()
            .pickerStyle(.segmented)
            .frame(width: 90)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 8)
    }

    @ViewBuilder
    private var diffContent: some View {
        if state.isLoadingDiff && state.diff == nil {
            ProgressView(copy.loading)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else if let fullDiff = state.diff, let diff = state.filteredDiff {
            if fullDiff.isEmpty {
                placeholder(copy.noChanges)
            } else if diff.isEmpty {
                placeholder(copy.noSearchResults)
            } else if state.viewMode == .grid {
                gridContent(diff)
            } else {
                listContent(diff)
            }
        } else {
            Spacer()
        }
    }

    private func placeholder(_ text: String) -> some View {
        Text(text)
            .foregroundStyle(.secondary)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    // MARK: - Sections

    private struct DiffEntry: Identifiable {
        let rowID: String
        let item: SnapshotItem
        let symbol: String
        let tint: Color
        let detail: String?
        var id: String { rowID }
    }

    private struct DiffSection: Identifiable {
        let key: String
        let title: String
        let entries: [DiffEntry]
        var id: String { key }
    }

    private func sections(for diff: SnapshotDiff) -> [DiffSection] {
        let isCurrent = state.compareMode == .current
        let added = DiffSection(
            key: "added",
            title: isCurrent ? copy.onlyInBackupSection : copy.addedSection,
            entries: diff.added.map {
                DiffEntry(rowID: BackupHistoryState.rowID("added", $0.id), item: $0, symbol: "plus.circle.fill", tint: .green, detail: nil)
            }
        )
        let removed = DiffSection(
            key: "removed",
            title: isCurrent ? copy.onlyNowSection : copy.removedSection,
            entries: diff.removed.map {
                DiffEntry(
                    rowID: BackupHistoryState.rowID("removed", $0.id),
                    item: $0,
                    symbol: isCurrent ? "sparkles" : "minus.circle.fill",
                    tint: isCurrent ? .blue : .red,
                    detail: nil
                )
            }
        )
        let modified = DiffSection(
            key: "modified",
            title: copy.modifiedSection,
            entries: diff.modified.map {
                DiffEntry(rowID: BackupHistoryState.rowID("modified", $0.id), item: $0.new, symbol: "pencil.circle.fill", tint: .orange, detail: changeDetail($0))
            }
        )
        return [added, removed, modified].filter { !$0.entries.isEmpty }
    }

    private func listContent(_ diff: SnapshotDiff) -> some View {
        List {
            firstBackupNote
            ForEach(sections(for: diff)) { section in
                Section(header: sectionHeader(section.title, count: section.entries.count, rowIDs: section.entries.map(\.rowID))) {
                    ForEach(section.entries) { entry in
                        DiffItemRow(
                            item: entry.item,
                            symbol: entry.symbol,
                            tint: entry.tint,
                            group: state.pinboard(for: entry.item.pinboardID),
                            detail: entry.detail,
                            isSelected: state.selectedRowIDs.contains(entry.rowID),
                            copy: copy
                        ) {
                            state.toggleRow(entry.rowID)
                        }
                    }
                }
            }
            pinboardSection(diff.pinboards)
        }
        .listStyle(.inset)
    }

    private func gridContent(_ diff: SnapshotDiff) -> some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 18) {
                firstBackupNote
                    .padding(.horizontal, 16)
                ForEach(sections(for: diff)) { section in
                    VStack(alignment: .leading, spacing: 10) {
                        sectionHeader(section.title, count: section.entries.count, rowIDs: section.entries.map(\.rowID))
                            .font(.system(size: 12, weight: .semibold))
                            .foregroundStyle(.secondary)
                            .padding(.horizontal, 16)
                        LazyVGrid(
                            columns: [GridItem(.adaptive(minimum: 268, maximum: 268), spacing: 16, alignment: .top)],
                            alignment: .leading,
                            spacing: 18
                        ) {
                            ForEach(Array(section.entries.enumerated()), id: \.element.id) { index, entry in
                                gridCard(entry, index: index)
                            }
                        }
                        .padding(.horizontal, 16)
                    }
                }
                if !diff.pinboards.isEmpty {
                    List { pinboardSection(diff.pinboards) }
                        .listStyle(.inset)
                        .frame(height: CGFloat(diff.pinboards.count) * 30 + 40)
                }
            }
            .padding(.vertical, 14)
        }
        .background(Color.black.opacity(0.25))
    }

    private func gridCard(_ entry: DiffEntry, index: Int) -> some View {
        let item = state.displayItem(entry.item)
        let group = state.pinboard(for: entry.item.pinboardID)
        let isSelected = state.selectedRowIDs.contains(entry.rowID)
        return VStack(alignment: .leading, spacing: 6) {
            ClipboardCard(
                item: item,
                index: index,
                accentHex: group?.colorHex ?? "#6EA7F7",
                sourceColorHex: ClipboardSourceAppearance.colorHex(for: item),
                pinboardName: group?.name,
                showsPinboardReference: true,
                pinboards: [],
                copy: copy,
                isSelected: isSelected,
                allowsDrag: false,
                allowsReorder: false,
                reorderFrame: nil,
                onSelect: { state.toggleRow(entry.rowID) },
                onMouseDown: { _ in },
                dragPayload: { "" },
                onPaste: {},
                onPastePlain: {},
                onFavorite: {},
                onPin: {},
                onDelete: {},
                onAssign: { _ in },
                onRename: { _ in },
                onTitleEditingChanged: { _ in },
                onReorderChanged: { _ in },
                onReorderEnded: { _ in },
                isReadOnly: true
            )
            .overlay(alignment: .topLeading) {
                HStack(spacing: 4) {
                    SelectionMark(isSelected: isSelected)
                    Image(systemName: entry.symbol)
                        .foregroundStyle(entry.tint)
                }
                .font(.system(size: 14, weight: .semibold))
                .padding(5)
                .background(.black.opacity(0.55), in: Capsule())
                .offset(x: -6, y: -8)
            }

            if let detail = entry.detail {
                Text(detail)
                    .font(.system(size: 11))
                    .foregroundStyle(.orange)
                    .lineLimit(2)
                    .frame(width: 268, alignment: .leading)
            }
        }
        .padding(.top, 8)
        .padding(.leading, 6)
    }

    @ViewBuilder
    private var firstBackupNote: some View {
        if state.isFirstSnapshot && state.compareMode == .previous {
            Text(copy.firstBackup)
                .font(.system(size: 12))
                .foregroundStyle(.secondary)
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
                            GroupChip(name: pinboardTitle(change), colorHex: pinboard.colorHex)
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
    let group: SnapshotPinboard?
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
                        if let group {
                            GroupChip(name: group.name, colorHex: group.colorHex)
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

private struct GroupChip: View {
    let name: String
    let colorHex: String

    var body: some View {
        HStack(spacing: 5) {
            Circle()
                .fill(Color(hex: colorHex))
                .frame(width: 8, height: 8)
            Text(name)
                .font(.system(size: 11, weight: .semibold))
                .lineLimit(1)
        }
        .foregroundStyle(.primary.opacity(0.85))
        .padding(.horizontal, 8)
        .padding(.vertical, 2)
        .background(Color(hex: colorHex).opacity(0.22), in: Capsule())
        .overlay(Capsule().stroke(Color(hex: colorHex).opacity(0.55), lineWidth: 1))
    }
}

private struct SelectionMark: View {
    let isSelected: Bool

    var body: some View {
        Image(systemName: isSelected ? "checkmark.square.fill" : "square")
            .foregroundStyle(isSelected ? Color.accentColor : .secondary)
    }
}
