import Foundation

enum AppLanguage: String, CaseIterable, Identifiable {
    case english
    case spanish

    var id: String { rawValue }

    var flag: String {
        switch self {
        case .english: return "🇺🇸"
        case .spanish: return "🇲🇽"
        }
    }

    var pickerTitle: String {
        switch self {
        case .english: return "English"
        case .spanish: return "Español"
        }
    }
}

struct AppCopy {
    let language: AppLanguage

    private func choose(_ english: String, _ spanish: String) -> String {
        language == .english ? english : spanish
    }

    var showApp: String { choose("Show \(AppBranding.displayName)", "Mostrar \(AppBranding.displayName)") }
    var preferences: String { choose("Preferences...", "Preferencias...") }
    var about: String { choose("About \(AppBranding.displayName)", "Acerca de \(AppBranding.displayName)") }
    var exportGroups: String { choose("Export groups...", "Exportar grupos...") }
    var importGroups: String { choose("Import groups...", "Importar grupos...") }
    var pauseCapture: String { choose("Pause Capture", "Pausar captura") }
    var resumeCapture: String { choose("Resume Capture", "Reanudar captura") }
    var close: String { choose("Close", "Cerrar") }
    var quit: String { choose("Quit", "Salir") }

    var general: String { choose("General", "General") }
    var shortcuts: String { choose("Shortcuts", "Atajos") }
    var aboutTab: String { choose("About", "Acerca de") }
    var version: String { choose("Version", "Versión") }
    var createdBy: String { choose("Created by", "Creado por") }
    var license: String { choose("MIT License", "Licencia MIT") }
    var developerGitHub: String { choose("GitHub Profile", "Perfil GitHub") }
    var projectGitHub: String { choose("Project on GitHub", "Proyecto GitHub") }
    var copyright: String { choose("Copyright © 2026 VlV. Released under the MIT License.", "Copyright © 2026 VlV. Publicado bajo Licencia MIT.") }
    var languageLabel: String { choose("Language:", "Idioma:") }
    var launch: String { choose("Launch:", "Arranque:") }
    var integration: String { choose("Integration:", "Integración:") }
    var other: String { choose("Other:", "Otros:") }
    var historyRetention: String { choose("History retention:", "Capacidad historial:") }
    var jsonBackup: String { choose("JSON backup:", "Respaldo JSON:") }
    var launchAtLogin: String { choose("Launch \(AppBranding.displayName) at login", "Ejecutar \(AppBranding.displayName) al arranque del sistema") }
    var enableDirectPaste: String { choose("Enable Direct Paste", "Activar Direct Paste") }
    var pastePlainText: String { choose("Always paste as plain text", "Pegar siempre como texto plano") }
    var enableSounds: String { choose("Enable sound effects", "Activar efectos de sonido") }
    var showMenuBarIcon: String { choose("Show \(AppBranding.displayName) in menu bar", "Mostrar icono de \(AppBranding.displayName) en barra de menú") }
    var clearHistory: String { choose("Clear clipboard history", "Limpiar historial del portapapeles") }

    var activatePaste: String { choose("Activate Paste:", "Activar Paste:") }
    var nextPinboard: String { choose("Show next pinboard:", "Mostrar siguiente Pinboard:") }
    var previousPinboard: String { choose("Show previous pinboard:", "Mostrar Pinboard anterior:") }
    var quickPaste: String { choose("Quick paste:", "Pegado rápido:") }
    var plainTextMode: String { choose("Plain-text mode:", "Modo texto plano:") }
    var none: String { choose("None", "Ninguno") }
    var command: String { choose("⌘ Command", "⌘ Comando") }
    var shift: String { choose("⇧ Shift", "⇧ Mayús") }

    var search: String { choose("Search", "Buscar") }
    var clipboardHistory: String { choose("Clipboard History", "Historial del portapapeles") }
    var newGroup: String { choose("New group", "Nuevo grupo") }
    var editGroup: String { choose("Edit group", "Editar grupo") }
    var create: String { choose("Create", "Crear") }
    var save: String { choose("Save", "Guardar") }
    var cancel: String { choose("Cancel", "Cancelar") }
    var name: String { choose("Name", "Nombre") }
    var rename: String { choose("Rename", "Renombrar") }
    var delete: String { choose("Delete", "Eliminar") }
    var deleteGroupConfirmationTitle: String { choose("Delete group?", "¿Eliminar grupo?") }
    var clearHistoryConfirmationTitle: String { choose("Clear clipboard history?", "¿Limpiar historial del portapapeles?") }
    var addGroup: String { choose("Add group", "Agregar grupo") }
    var emptyHistory: String { choose("Copy something to start your history", "Copia algo para iniciar el historial") }
    var shortcutOpensApp: String { choose(" opens ", " abre ") }
    var paste: String { choose("Paste", "Pegar") }
    var pastePlainTextAction: String { choose("Paste as plain text", "Pegar como texto plano") }
    var favorite: String { choose("Favorite", "Favorito") }
    var removeFavorite: String { choose("Remove favorite", "Quitar favorito") }
    var pin: String { choose("Pin", "Fijar") }
    var unpin: String { choose("Unpin", "Desfijar") }
    var moveToGroup: String { choose("Move to group", "Mover a grupo") }
    var noGroup: String { choose("No group", "Sin grupo") }

    var exportTitle: String { choose("Export groups", "Exportar grupos") }
    var exportMessage: String { choose("Save groups and grouped text in a JSON backup. General history and images are left out.", "Guardar grupos y textos agrupados en un respaldo JSON. Historial general e imágenes quedan fuera.") }
    var exportComplete: String { choose("Export complete", "Exportación completada") }
    var exportFailed: String { choose("Could not export", "No se pudo exportar") }
    var importTitle: String { choose("Import groups", "Importar grupos") }
    var importMessage: String { choose("Select a JSON backup of grouped text exported from Paste vlv.", "Selecciona un respaldo JSON de grupos con textos agrupados exportado desde Paste vlv.") }
    var importComplete: String { choose("Import complete", "Importación completada") }
    var importFailed: String { choose("Could not import", "No se pudo importar") }
    var file: String { choose("File", "Archivo") }

    // MARK: Backups

    var backups: String { choose("Backups:", "Backups:") }
    var backupHistoryMenu: String { choose("Backup History...", "Historial de backups...") }
    var backupHistoryTitle: String { choose("Backup History", "Historial de backups") }
    var enableBackups: String { choose("Back up automatically", "Hacer backup automático") }
    var backupEvery: String { choose("Every", "Cada") }
    var backupKeep: String { choose("Keep", "Conservar") }
    var backupNow: String { choose("Back Up Now", "Hacer backup ahora") }
    var openBackupHistory: String { choose("Open History...", "Abrir historial...") }
    var noBackupsYet: String { choose("No backups yet", "Aún no hay backups") }
    var backupUpToDate: String { choose("No changes since the last backup.", "Sin cambios desde el último backup.") }
    var compareWith: String { choose("Compare with:", "Comparar con:") }
    var comparePrevious: String { choose("Previous backup", "Backup anterior") }
    var compareCurrent: String { choose("Current state", "Estado actual") }
    var addedSection: String { choose("Added", "Agregadas") }
    var removedSection: String { choose("Deleted", "Eliminadas") }
    var modifiedSection: String { choose("Changed", "Modificadas") }
    var groupsSection: String { choose("Groups", "Grupos") }
    var onlyInBackupSection: String { choose("Missing now (in this backup)", "Faltan ahora (están en este backup)") }
    var onlyNowSection: String { choose("New since this backup", "Nuevas desde este backup") }
    var noChanges: String { choose("No changes", "Sin cambios") }
    var firstBackup: String { choose("First backup: everything it contains", "Primer backup: todo lo que contiene") }
    var restoreSelected: String { choose("Restore Selected", "Restaurar seleccionadas") }
    var revertAll: String { choose("Revert Everything to This Backup...", "Revertir todo a este backup...") }
    var deleteBackup: String { choose("Delete Backup", "Eliminar backup") }
    var revertConfirmationTitle: String { choose("Revert everything to this backup?", "¿Revertir todo a este backup?") }
    var revertConfirmationButton: String { choose("Revert", "Revertir") }
    var deleteBackupConfirmationTitle: String { choose("Delete this backup?", "¿Eliminar este backup?") }
    var deleteBackupConfirmationMessage: String { choose("This backup will be removed from disk. This cannot be undone.", "Este backup se borrará del disco. No se puede deshacer.") }
    var revertFailed: String { choose("Could not revert", "No se pudo revertir") }
    var selectBackup: String { choose("Select a backup", "Selecciona un backup") }
    var loading: String { choose("Loading...", "Cargando...") }
    var today: String { choose("Today", "Hoy") }
    var yesterday: String { choose("Yesterday", "Ayer") }
    var noTitle: String { choose("(empty)", "(vacío)") }
    var searchBackup: String { choose("Search this backup", "Buscar en este backup") }
    var listView: String { choose("List", "Lista") }
    var gridView: String { choose("Cards", "Tarjetas") }
    var noSearchResults: String { choose("No matches", "Sin resultados") }

    func lastBackup(_ date: Date?) -> String {
        guard let date else { return noBackupsYet }
        let formatter = RelativeDateTimeFormatter()
        formatter.locale = Locale(identifier: language == .english ? "en_US" : "es_MX")
        formatter.unitsStyle = .full
        return choose("Last backup: ", "Último backup: ") + formatter.localizedString(for: date, relativeTo: Date())
    }

    func revertConfirmationMessage(_ date: String) -> String {
        choose(
            "Items, groups and history will go back to how they were on \(date). A safety backup of the current state is made first, so you can undo this from this window.",
            "Tarjetas, grupos e historial volverán a como estaban el \(date). Antes se crea un backup de seguridad del estado actual, así que puedes deshacerlo desde esta ventana."
        )
    }

    func backupIntervalTitle(_ interval: BackupInterval) -> String {
        switch interval {
        case .oneHour: return choose("1 hour", "1 hora")
        case .oneDay: return choose("24 hours", "24 horas")
        default: return choose("\(interval.rawValue) hours", "\(interval.rawValue) horas")
        }
    }

    func backupRetentionTitle(_ retention: BackupRetention) -> String {
        choose("\(retention.rawValue) days", "\(retention.rawValue) días")
    }

    func backupReasonTitle(_ reason: SnapshotReason) -> String {
        switch reason {
        case .automatic: return choose("Automatic", "Automático")
        case .manual: return choose("Manual", "Manual")
        case .preRevert: return choose("Before revert", "Antes de revertir")
        }
    }

    func snapshotFieldTitle(_ field: SnapshotField) -> String {
        switch field {
        case .title: return choose("title", "título")
        case .content: return choose("content", "contenido")
        case .group: return choose("group", "grupo")
        case .favorite: return choose("favorite", "favorito")
        case .pinned: return choose("pinned", "fijado")
        case .order: return choose("order", "orden")
        case .history: return choose("visible in history", "visible en historial")
        }
    }

    func restoreAction(itemCount: Int) -> String {
        choose("Restore \(itemCount) selected", "Restaurar \(itemCount) seleccionadas")
    }

    func removeAction(itemCount: Int) -> String {
        choose("Remove \(itemCount) new", "Quitar \(itemCount) nuevas")
    }

    func pinboardChangeTitle(_ kind: SnapshotPinboardChangeKind) -> String {
        switch kind {
        case .added: return choose("added", "agregado")
        case .removed: return choose("deleted", "eliminado")
        case .modified: return choose("changed", "modificado")
        }
    }

    func retentionTitle(for policy: RetentionPolicy) -> String {
        switch (language, policy) {
        case (.english, .oneDay): return "Day"
        case (.english, .oneWeek): return "Week"
        case (.english, .oneMonth): return "Month"
        case (.english, .oneYear): return "Year"
        case (.english, .forever): return "Forever"
        case (.spanish, .oneDay): return "Día"
        case (.spanish, .oneWeek): return "Semana"
        case (.spanish, .oneMonth): return "Mes"
        case (.spanish, .oneYear): return "Año"
        case (.spanish, .forever): return "Sin límite"
        }
    }

    func clipboardKindTitle(_ kind: ClipboardKind) -> String {
        switch (language, kind) {
        case (.english, .text): return "Text"
        case (.english, .link): return "Link"
        case (.english, .image): return "Image"
        case (.english, .file): return "File"
        case (.spanish, .text): return "Texto"
        case (.spanish, .link): return "Enlace"
        case (.spanish, .image): return "Imagen"
        case (.spanish, .file): return "Archivo"
        }
    }

    func files(_ count: Int) -> String {
        switch language {
        case .english:
            return count == 1 ? "1 file" : "\(count) files"
        case .spanish:
            return count == 1 ? "1 archivo" : "\(count) archivos"
        }
    }

    var multipleFiles: String { choose("Various files", "Varios archivos") }

    func deleteGroupMessage(_ name: String) -> String {
        choose(
            "Delete \"\(name)\"? Its items will return to clipboard history.",
            "¿Eliminar \"\(name)\"? Sus elementos volverán al historial del portapapeles."
        )
    }

    var clearHistoryConfirmationMessage: String {
        choose(
            "Ungrouped items will be deleted. Items in groups will only be removed from history.",
            "Los elementos sin grupo se eliminarán. Los elementos en grupos solo se quitarán del historial."
        )
    }

    func colorName(_ hex: String) -> String {
        switch hex {
        case "#F85B5B": return choose("Red", "Rojo")
        case "#F59E0B": return choose("Orange", "Naranja")
        case "#FACC15": return choose("Yellow", "Amarillo")
        case "#63D957": return choose("Green", "Verde")
        case "#38BDF8": return choose("Blue", "Azul")
        case "#C084FC": return choose("Purple", "Morado")
        default: return choose("Gray", "Gris")
        }
    }

    func characters(_ count: Int) -> String {
        choose("\(count) characters", "\(count) caracteres")
    }

    func itemKindDetail(_ kind: ClipboardKind) -> String {
        switch kind {
        case .image: return choose("image", "imagen")
        case .file: return choose("file", "archivo")
        case .text, .link: return ""
        }
    }
}
