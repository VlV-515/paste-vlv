import AppKit
import Carbon.HIToolbox
import SwiftUI

struct PreferencesView: View {
    @ObservedObject var appState: AppState

    var body: some View {
        TabView {
            GeneralPreferencesView(appState: appState)
                .tabItem {
                    Label(AppCopy(language: appState.appLanguage).general, systemImage: "switch.2")
                }

            ShortcutsPreferencesView(appState: appState)
                .tabItem {
                    Label(AppCopy(language: appState.appLanguage).shortcuts, systemImage: "command")
                }

            AboutView(language: appState.appLanguage)
                .tabItem {
                    Label(AppCopy(language: appState.appLanguage).aboutTab, systemImage: "info.circle")
                }
        }
        .frame(width: 620, height: 620)
    }
}

struct AboutView: View {
    let language: AppLanguage
    let expanded: Bool

    init(language: AppLanguage, expanded: Bool = false) {
        self.language = language
        self.expanded = expanded
    }

    private var copy: AppCopy { AppCopy(language: language) }
    private var topSpacing: CGFloat { expanded ? 118 : 56 }
    private var iconSize: CGFloat { expanded ? 96 : 72 }
    private var horizontalInset: CGFloat { expanded ? 230 : 128 }

    var body: some View {
        ZStack {
            Color(red: 0.125, green: 0.137, blue: 0.22)

            VStack(spacing: 0) {
                Spacer(minLength: topSpacing)

                AboutApplicationIcon()
                    .frame(width: iconSize, height: iconSize)

                Text(AppBranding.displayName)
                    .font(.system(size: expanded ? 29 : 24, weight: .bold))
                    .padding(.top, expanded ? 36 : 28)

                Text("\(copy.version) \(AppBranding.version)")
                    .font(.system(size: expanded ? 14 : 13, weight: .semibold))
                    .foregroundStyle(.white.opacity(0.62))
                    .padding(.top, expanded ? 8 : 6)

                Divider()
                    .overlay(.white.opacity(0.16))
                    .padding(.top, expanded ? 52 : 30)
                    .padding(.horizontal, horizontalInset)

                Text("\(copy.createdBy) VlV")
                    .font(.system(size: expanded ? 15 : 14, weight: .medium))
                    .foregroundStyle(.white.opacity(0.68))
                    .padding(.top, expanded ? 42 : 28)

                HStack(spacing: 10) {
                    AboutLink(title: copy.developerGitHub, systemImage: "person.crop.circle", url: AppBranding.developerURL, expanded: expanded)
                    AboutLink(title: copy.projectGitHub, systemImage: "chevron.left.forwardslash.chevron.right", url: AppBranding.projectURL, expanded: expanded)
                    AboutLink(title: copy.license, systemImage: "doc.text", url: AppBranding.licenseURL, expanded: expanded)
                }
                .padding(.top, expanded ? 20 : 14)

                Spacer(minLength: expanded ? 92 : 36)

                Divider()
                    .overlay(.white.opacity(0.16))
                    .padding(.horizontal, horizontalInset)

                Text(copy.copyright)
                    .font(.system(size: expanded ? 12 : 11, weight: .medium))
                    .foregroundStyle(.white.opacity(0.56))
                    .padding(.top, expanded ? 20 : 15)
                    .padding(.bottom, expanded ? 38 : 25)
            }
        }
        .foregroundStyle(.white)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

private struct AboutApplicationIcon: View {
    var body: some View {
        Image(nsImage: AppBranding.makeAboutIcon())
            .resizable()
            .scaledToFit()
            .clipShape(RoundedRectangle(cornerRadius: 15, style: .continuous))
            .shadow(color: .black.opacity(0.35), radius: 9, y: 4)
    }
}

private struct AboutLink: View {
    let title: String
    let systemImage: String
    let url: URL
    let expanded: Bool

    var body: some View {
        Link(destination: url) {
            Label(title, systemImage: systemImage)
                .font(.system(size: expanded ? 14 : 12, weight: .semibold))
                .foregroundStyle(.white.opacity(0.86))
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
                .padding(.horizontal, expanded ? 17 : 12)
                .frame(height: expanded ? 34 : 26)
                .background(.white.opacity(0.11), in: RoundedRectangle(cornerRadius: expanded ? 8 : 6, style: .continuous))
        }
    }
}

private struct GeneralPreferencesView: View {
    @ObservedObject var appState: AppState
    @State private var isConfirmingClearHistory = false

    var body: some View {
        let copy = AppCopy(language: appState.appLanguage)
        VStack(alignment: .leading, spacing: 18) {
            SettingsRow(title: copy.languageLabel) {
                Picker("", selection: $appState.appLanguage) {
                    ForEach(AppLanguage.allCases) { language in
                        Text("\(language.flag) \(language.pickerTitle)").tag(language)
                    }
                }
                .labelsHidden()
                .frame(width: 180, alignment: .leading)
            }

            SettingsRow(title: copy.launch) {
                Toggle(copy.launchAtLogin, isOn: $appState.launchAtLoginEnabled)
            }

            SettingsRow(title: copy.integration) {
                VStack(alignment: .leading, spacing: 8) {
                    Toggle(copy.enableDirectPaste, isOn: $appState.directPasteEnabled)
                    Toggle(copy.pastePlainText, isOn: $appState.pastePlainTextByDefault)
                }
            }

            SettingsRow(title: copy.other) {
                VStack(alignment: .leading, spacing: 8) {
                    Toggle(copy.enableSounds, isOn: $appState.soundEffectsEnabled)
                    Toggle(copy.showMenuBarIcon, isOn: $appState.showMenuBarIcon)
                }
            }

            SettingsRow(title: copy.historyRetention) {
                Picker("", selection: $appState.retentionPolicy) {
                    ForEach(RetentionPolicy.allCases) { policy in
                        Text(copy.retentionTitle(for: policy)).tag(policy)
                    }
                }
                .labelsHidden()
                .pickerStyle(.segmented)
                .frame(width: 360)
            }

            HStack {
                Spacer()
                Button(copy.clearHistory) {
                    isConfirmingClearHistory = true
                }
                Spacer()
            }

            SettingsRow(title: copy.jsonBackup) {
                HStack(spacing: 10) {
                    Button(copy.exportGroups) {
                        appState.exportHistoryInteractively()
                    }
                    Button(copy.importGroups) {
                        appState.importHistoryInteractively()
                    }
                }
            }

            SettingsRow(title: copy.backups) {
                VStack(alignment: .leading, spacing: 8) {
                    Toggle(copy.enableBackups, isOn: $appState.backupsEnabled)
                        .fixedSize()

                    Grid(alignment: .leading, horizontalSpacing: 8, verticalSpacing: 6) {
                        GridRow {
                            Text(copy.backupEvery)
                                .fixedSize()
                                .gridColumnAlignment(.trailing)
                            Picker("", selection: $appState.backupInterval) {
                                ForEach(BackupInterval.allCases) { interval in
                                    Text(copy.backupIntervalTitle(interval)).tag(interval)
                                }
                            }
                            .labelsHidden()
                            .fixedSize()
                        }
                        GridRow {
                            Text(copy.backupKeep)
                                .fixedSize()
                            Picker("", selection: $appState.backupRetention) {
                                ForEach(BackupRetention.allCases) { retention in
                                    Text(copy.backupRetentionTitle(retention)).tag(retention)
                                }
                            }
                            .labelsHidden()
                            .fixedSize()
                        }
                    }
                    .disabled(!appState.backupsEnabled)

                    HStack(spacing: 10) {
                        Button(copy.backupNow) {
                            appState.createSnapshot(reason: .manual)
                        }
                        .fixedSize()
                        Button(copy.openBackupHistory) {
                            appState.onOpenBackupHistory?()
                        }
                        .fixedSize()
                    }

                    Text(copy.lastBackup(appState.lastBackupDate))
                        .font(.system(size: 11))
                        .foregroundStyle(.secondary)
                }
            }

            Spacer()
        }
        .toggleStyle(.checkbox)
        .padding(.top, 22)
        .padding(.horizontal, 34)
        .padding(.bottom, 18)
        .alert(copy.clearHistoryConfirmationTitle, isPresented: $isConfirmingClearHistory) {
            Button(copy.delete, role: .destructive) {
                appState.clearHistory()
            }
            Button(copy.cancel, role: .cancel) {}
        } message: {
            Text(copy.clearHistoryConfirmationMessage)
        }
    }
}

private struct ShortcutsPreferencesView: View {
    @ObservedObject var appState: AppState

    var body: some View {
        let copy = AppCopy(language: appState.appLanguage)
        VStack(alignment: .leading, spacing: 16) {
            SettingsRow(title: copy.activatePaste) {
                HStack(spacing: 8) {
                    ShortcutRecorder(shortcut: $appState.openShortcut, language: appState.appLanguage)
                        .frame(width: 160, height: 28)

                    Button {
                        appState.openShortcut = .defaultOpen
                    } label: {
                        Image(systemName: "xmark")
                    }
                    .buttonStyle(.borderless)
                    .frame(width: 28, height: 28)
                }
                .frame(width: 196, alignment: .leading)
            }

            SettingsRow(title: copy.nextPinboard) {
                StaticShortcutField(title: copy.none)
                    .frame(width: 160)
                    .frame(width: 196, alignment: .leading)
            }

            SettingsRow(title: copy.previousPinboard) {
                StaticShortcutField(title: copy.none)
                    .frame(width: 160)
                    .frame(width: 196, alignment: .leading)
            }

            SettingsRow(title: copy.quickPaste) {
                HStack(spacing: 8) {
                    StaticShortcutField(title: copy.command)
                        .frame(width: 126)
                    Text("+ 1..9")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(.primary)
                }
                .frame(width: 196, alignment: .leading)
            }

            SettingsRow(title: copy.plainTextMode) {
                StaticShortcutField(title: copy.shift)
                    .frame(width: 126)
                    .frame(width: 196, alignment: .leading)
            }

            Spacer()
        }
        .padding(.top, 26)
        .padding(.horizontal, 54)
        .padding(.bottom, 18)
    }
}

private struct SettingsRow<Content: View>: View {
    let title: String
    @ViewBuilder let content: Content

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 14) {
            Text(title)
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(.primary)
                .multilineTextAlignment(.trailing)
                .lineLimit(2)
                .fixedSize(horizontal: false, vertical: true)
                .frame(width: 190, alignment: .trailing)
            content
                .frame(minWidth: 220, alignment: .leading)
        }
    }
}

private struct StaticShortcutField: View {
    let title: String

    var body: some View {
        Text(title)
            .font(.system(size: 13, weight: .semibold))
            .foregroundStyle(.primary)
            .frame(height: 26)
            .frame(maxWidth: .infinity)
            .background(Color(nsColor: .textBackgroundColor))
            .overlay(
                RoundedRectangle(cornerRadius: 4)
                    .stroke(Color(nsColor: .separatorColor), lineWidth: 1)
            )
            .clipShape(RoundedRectangle(cornerRadius: 4))
    }
}

private struct ShortcutRecorder: NSViewRepresentable {
    @Binding var shortcut: HotKeyShortcut
    let language: AppLanguage

    func makeNSView(context: Context) -> ShortcutCaptureView {
        let view = ShortcutCaptureView()
        view.onShortcut = { shortcut = $0 }
        view.shortcut = shortcut
        view.language = language
        return view
    }

    func updateNSView(_ nsView: ShortcutCaptureView, context: Context) {
        nsView.shortcut = shortcut
        nsView.language = language
    }
}

private final class ShortcutCaptureView: NSView {
    var onShortcut: ((HotKeyShortcut) -> Void)?
    var language: AppLanguage = .english

    var shortcut: HotKeyShortcut = .defaultOpen {
        didSet {
            label.stringValue = shortcut.displayName
        }
    }

    private let label = NSTextField(labelWithString: "")

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        wantsLayer = true
        layer?.backgroundColor = NSColor.textBackgroundColor.cgColor
        layer?.cornerRadius = 4
        layer?.borderColor = NSColor.separatorColor.cgColor
        layer?.borderWidth = 1

        label.alignment = .center
        label.font = .systemFont(ofSize: 13)
        label.textColor = .labelColor
        label.translatesAutoresizingMaskIntoConstraints = false
        addSubview(label)

        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 8),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -8),
            label.centerYAnchor.constraint(equalTo: centerYAnchor)
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override var acceptsFirstResponder: Bool { true }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
    }

    override func becomeFirstResponder() -> Bool {
        layer?.borderColor = NSColor.controlAccentColor.cgColor
        return true
    }

    override func resignFirstResponder() -> Bool {
        layer?.borderColor = NSColor.separatorColor.cgColor
        return true
    }

    override func keyDown(with event: NSEvent) {
        guard event.keyCode != UInt16(kVK_Escape) else {
            window?.makeFirstResponder(nil)
            return
        }

        let modifiers = event.modifierFlags.carbonHotKeyModifiers
        guard modifiers != 0 else { return }

        let keyName = event.displayKeyName(language: language)
        let displayName = event.modifierFlags.shortcutPrefix + keyName
        onShortcut?(
            HotKeyShortcut(
                keyCode: UInt32(event.keyCode),
                modifiers: modifiers,
                displayName: displayName
            )
        )
    }
}

private extension NSEvent.ModifierFlags {
    var carbonHotKeyModifiers: UInt32 {
        var modifiers: UInt32 = 0
        if contains(.command) { modifiers |= UInt32(cmdKey) }
        if contains(.shift) { modifiers |= UInt32(shiftKey) }
        if contains(.option) { modifiers |= UInt32(optionKey) }
        if contains(.control) { modifiers |= UInt32(controlKey) }
        return modifiers
    }

    var shortcutPrefix: String {
        var value = ""
        if contains(.control) { value += "⌃" }
        if contains(.option) { value += "⌥" }
        if contains(.shift) { value += "⇧" }
        if contains(.command) { value += "⌘" }
        return value
    }
}

private extension NSEvent {
    func displayKeyName(language: AppLanguage) -> String {
        if keyCode == UInt16(kVK_ANSI_Semicolon) {
            return modifierFlags.contains(.shift) ? "Ñ" : "ñ"
        }

        if keyCode == UInt16(kVK_Space) {
            return language == .english ? "Space" : "Espacio"
        }

        let value = charactersIgnoringModifiers ?? characters ?? ""
        if value.isEmpty {
            return "Key \(keyCode)"
        }
        return value.uppercased()
    }
}
