/** Interface texts: `key: [English, Spanish]`. Menus of macOS have theirs in `tray.rs`. */
export const messages = {
  history: ['History', 'Historial'],
  search: ['Search', 'Buscar'],
  clearSearch: ['Clear search', 'Borrar búsqueda'],
  options: ['Options', 'Opciones'],
  now: ['now', 'ahora'],

  'kind.text': ['Text', 'Texto'],
  'kind.link': ['Link', 'Enlace'],
  'kind.image': ['Image', 'Imagen'],
  'kind.file': ['File', 'Archivo'],
  'kind.code': ['Code', 'Código'],
  'kind.color': ['Color', 'Color'],
  files: ['{count} files', '{count} archivos'],
  moreFiles: ['and {count} more', 'y {count} más'],
  characters: ['{count} characters', '{count} caracteres'],
  oneCharacter: ['1 character', '1 carácter'],
  missingImage: ['The image is no longer there', 'La imagen ya no está ahí'],

  paste: ['Paste', 'Pegar'],
  pastePlain: ['Paste as plain text', 'Pegar como texto plano'],
  favorite: ['Add to favorites', 'Agregar a favoritos'],
  unfavorite: ['Remove from favorites', 'Quitar de favoritos'],
  isFavorite: ['Favorite', 'Favorito'],
  pin: ['Pin', 'Fijar'],
  unpin: ['Unpin', 'Desfijar'],
  isPinned: ['Pinned', 'Fijado'],
  moveToGroup: ['Move to group…', 'Mover a grupo…'],
  noGroup: ['No group', 'Sin grupo'],
  rename: ['Rename', 'Renombrar'],
  title: ['Title', 'Título'],
  delete: ['Delete', 'Eliminar'],
  deleteMany: ['Delete {count}', 'Eliminar {count}'],
  deleted: ['Item deleted', 'Elemento eliminado'],
  deletedMany: ['{count} items deleted', '{count} elementos eliminados'],
  undo: ['Undo', 'Deshacer'],
  items: ['{count} items', '{count} elementos'],
  moveLeft: ['Move left', 'Mover a la izquierda'],
  moveRight: ['Move right', 'Mover a la derecha'],

  newGroup: ['New group', 'Nuevo grupo'],
  newGroupFor: ['New group…', 'Nuevo grupo…'],
  editGroup: ['Edit group', 'Editar grupo'],
  editGroupMore: ['Edit…', 'Editar…'],
  name: ['Name', 'Nombre'],
  color: ['Color', 'Color'],
  create: ['Create', 'Crear'],
  save: ['Save', 'Guardar'],
  cancel: ['Cancel', 'Cancelar'],
  close: ['Close', 'Cerrar'],
  deleteGroup: ['Delete group…', 'Eliminar grupo…'],
  deleteGroupTitle: ['Delete the group “{name}”?', '¿Eliminar el grupo “{name}”?'],
  deleteGroupBody: ['Its items go back to the history.', 'Sus elementos vuelven al historial.'],
  'color.#F85B5B': ['Red', 'Rojo'],
  'color.#F59E0B': ['Orange', 'Naranja'],
  'color.#FACC15': ['Yellow', 'Amarillo'],
  'color.#63D957': ['Green', 'Verde'],
  'color.#38BDF8': ['Blue', 'Azul'],
  'color.#C084FC': ['Purple', 'Morado'],
  'color.#94A3B8': ['Gray', 'Gris'],

  pause: ['Pause capture', 'Pausar captura'],
  resume: ['Resume capture', 'Reanudar captura'],
  paused: ['Capture paused', 'Captura en pausa'],
  export: ['Export groups…', 'Exportar grupos…'],
  import: ['Import groups…', 'Importar grupos…'],
  backups: ['Backup history…', 'Historial de respaldos…'],
  preferences: ['Preferences…', 'Preferencias…'],
  quit: ['Quit Paste vlv', 'Salir de Paste vlv'],

  emptyTitle: ['Copy something to start your history', 'Copia algo para iniciar tu historial'],
  emptyBody: ['Text, links, images and files appear here. {keys} opens this panel.', 'Aquí aparecen textos, enlaces, imágenes y archivos. {keys} abre este panel.'],
  emptyGroupTitle: ['This group is empty', 'Este grupo está vacío'],
  emptyGroupBody: ['Drag cards from the history onto its tab, or use their menu.', 'Arrastra tarjetas del historial a su pestaña, o usa el menú de cada una.'],
  noMatch: ['Nothing matches “{search}”', 'Nada coincide con “{search}”'],

  prefs: ['Preferences', 'Preferencias'],
  general: ['General', 'General'],
  shortcuts: ['Shortcuts', 'Atajos'],
  backupsTab: ['Backups', 'Respaldos'],
  about: ['About', 'Acerca de'],

  appearance: ['Appearance', 'Apariencia'],
  languageLabel: ['Language', 'Idioma'],
  theme: ['Theme', 'Tema'],
  'theme.system': ['System', 'Sistema'],
  'theme.dark': ['Dark', 'Oscuro'],
  'theme.light': ['Light', 'Claro'],
  pasting: ['Pasting', 'Pegado'],
  directPaste: ['Paste directly into the app', 'Pegar directo en la app'],
  directPasteNote: ['Without this, choosing an item only copies it.', 'Sin esto, elegir un elemento solo lo copia.'],
  needsAccess: ['macOS has to allow it in Accessibility.', 'macOS debe permitirlo en Accesibilidad.'],
  allow: ['Allow…', 'Permitir…'],
  plainText: ['Always paste as plain text', 'Pegar siempre como texto plano'],
  plainTextNote: ['Files and images are not affected.', 'No afecta archivos ni imágenes.'],
  sounds: ['Play a sound when pasting', 'Reproducir un sonido al pegar'],
  system: ['System', 'Sistema'],
  login: ['Open at login', 'Abrir al iniciar sesión'],
  loginApproval: ['Allow it in System Settings, under Login Items.', 'Permítelo en Ajustes del Sistema, en Ítems de inicio.'],
  menuBarIcon: ['Show in the menu bar', 'Mostrar en la barra de menú'],
  menuBarNote: ['If you hide it, the shortcut still opens the panel.', 'Si lo ocultas, el atajo sigue abriendo el panel.'],

  openPanel: ['Open the panel', 'Abrir el panel'],
  recording: ['Press the keys…', 'Presiona las teclas…'],
  recordNote: ['Use ⌃, ⌥ or ⌘ and another key. Esc cancels.', 'Usa ⌃, ⌥ o ⌘ y otra tecla. Esc cancela.'],
  reset: ['Restore', 'Restablecer'],
  inPanel: ['In the panel', 'En el panel'],
  'keys.move': ['Choose a card', 'Elegir tarjeta'],
  'keys.extend': ['Select several', 'Seleccionar varias'],
  'keys.all': ['Select all', 'Seleccionar todo'],
  'keys.paste': ['Paste', 'Pegar'],
  'keys.plain': ['Paste as plain text', 'Pegar como texto plano'],
  'keys.quick': ['Paste one of the first nine', 'Pegar una de las primeras nueve'],
  'keys.groups': ['Change group', 'Cambiar de grupo'],
  'keys.group': ['Open one of the first nine groups', 'Abrir uno de los primeros nueve grupos'],
  'keys.history': ['Back to the history', 'Volver al historial'],
  'keys.delete': ['Delete', 'Eliminar'],
  'keys.undo': ['Undo delete', 'Deshacer eliminación'],
  'keys.close': ['Clear search, then close', 'Borrar búsqueda y luego cerrar'],

  retention: ['Keep the history for', 'Conservar el historial'],
  retentionNote: ['Grouped, favorite and pinned items never expire.', 'Los elementos agrupados, favoritos y fijados no caducan.'],
  'retention.oneDay': ['Day', 'Día'],
  'retention.oneWeek': ['Week', 'Semana'],
  'retention.oneMonth': ['Month', 'Mes'],
  'retention.oneYear': ['Year', 'Año'],
  'retention.forever': ['Forever', 'Siempre'],
  shorterTitle: ['Keep the history for less time?', '¿Conservar el historial menos tiempo?'],
  shorterBody: ['Older items will be deleted now.', 'Los elementos más viejos se eliminarán ahora.'],
  shorten: ['Delete older items', 'Eliminar los viejos'],
  capture: ['Capture', 'Captura'],
  pauseNote: ['What you copy meanwhile is never saved.', 'Lo que copies mientras tanto no se guarda.'],
  excluded: ['Excluded apps', 'Apps excluidas'],
  excludedNote: ['Nothing copied in these apps is saved. Passwords marked as private by their app are always skipped.', 'No se guarda lo que copies en estas apps. Las contraseñas que su app marca como privadas siempre se omiten.'],
  addApp: ['Add app', 'Agregar app'],
  noApps: ['Every open app is already here', 'Todas las apps abiertas ya están aquí'],
  removeApp: ['Stop excluding {name}', 'Dejar de excluir {name}'],
  storage: ['Storage', 'Almacenamiento'],
  clear: ['Clear…', 'Limpiar…'],
  clearLabel: ['Clear history', 'Limpiar historial'],
  clearNote: ['Items in groups stay in their group.', 'Los elementos con grupo se quedan en su grupo.'],
  clearTitle: ['Clear the history?', '¿Limpiar el historial?'],
  clearBody: ['Items without a group will be deleted.', 'Los elementos sin grupo se eliminarán.'],
  cleared: ['History cleared', 'Historial limpio'],
  eraseAll: ['Erase everything', 'Vaciar todo'],
  eraseAllNote: ['History, groups and backups. Preferences stay.', 'Historial, grupos y respaldos. Las preferencias se quedan.'],
  erase: ['Erase…', 'Vaciar…'],
  eraseTitle: ['Erase everything?', '¿Vaciar todo?'],
  eraseBody: [
    'The history, the groups with their items, favorites, pinned items and every backup will be deleted. This cannot be undone.',
    'Se eliminarán el historial, los grupos con sus elementos, los favoritos, los fijados y todos los respaldos. No se puede deshacer.',
  ],
  eraseBodyOld: ['If you came from version 1, its old database stays on this Mac.', 'Si vienes de la versión 1, su base de datos anterior se queda en esta Mac.'],
  erased: ['Everything erased', 'Todo vacío'],
  unused: ['Leftover images', 'Imágenes sobrantes'],
  unusedNote: ['{count} images from deleted items use {size}.', '{count} imágenes de elementos eliminados ocupan {size}.'],
  noUnused: ['There are none.', 'No hay ninguna.'],
  unusedTitle: ['Delete {count} leftover images?', '¿Eliminar {count} imágenes sobrantes?'],
  unusedBody: ['No item uses them. This cannot be undone.', 'Ningún elemento las usa. No se puede deshacer.'],
  unusedBodyOld: ['If you go back to version 1, items you deleted here may be missing their image.', 'Si vuelves a la versión 1, a los elementos que borraste aquí puede faltarles la imagen.'],

  autoBackup: ['Back up automatically', 'Respaldar automáticamente'],
  autoBackupNote: ['Backups stay on this Mac.', 'Los respaldos se quedan en esta Mac.'],
  every: ['Every', 'Cada'],
  hours: ['{count} h', '{count} h'],
  keepFor: ['Keep for', 'Conservar'],
  days: ['{count} days', '{count} días'],
  lastBackup: ['Last backup', 'Último respaldo'],
  noBackups: ['No backups yet', 'Aún no hay respaldos'],
  backUpNow: ['Back up now', 'Respaldar ahora'],
  backedUp: ['Backup saved', 'Respaldo guardado'],
  openHistory: ['Open history…', 'Abrir historial…'],
  groupsFile: ['Groups as a file', 'Grupos en un archivo'],
  groupsFileNote: ['A JSON file with the groups and their texts. Images and files are left out.', 'Un archivo JSON con los grupos y sus textos. No incluye imágenes ni archivos.'],
  exportShort: ['Export…', 'Exportar…'],
  importShort: ['Import…', 'Importar…'],

  version: ['Version {version}', 'Versión {version}'],
  tagline: ['Everything you copy, one shortcut away.', 'Todo lo que copias, a un atajo de distancia.'],
  createdBy: ['Created by VlV', 'Creado por VlV'],
  profile: ['GitHub profile', 'Perfil de GitHub'],
  project: ['Project on GitHub', 'Proyecto en GitHub'],
  license: ['MIT License', 'Licencia MIT'],
  copyright: ['Copyright © 2026 VlV. Released under the MIT License.', 'Copyright © 2026 VlV. Publicado bajo la Licencia MIT.'],

  backupHistory: ['Backup history', 'Historial de respaldos'],
  today: ['Today', 'Hoy'],
  yesterday: ['Yesterday', 'Ayer'],
  'reason.automatic': ['Automatic', 'Automático'],
  'reason.manual': ['Manual', 'Manual'],
  'reason.preRevert': ['Before reverting', 'Antes de revertir'],
  compareWith: ['Compare with', 'Comparar con'],
  'mode.previous': ['Previous backup', 'Respaldo anterior'],
  'mode.current': ['Current state', 'Estado actual'],
  searchBackup: ['Search this backup', 'Buscar en este respaldo'],
  view: ['View', 'Vista'],
  'view.list': ['List', 'Lista'],
  'view.grid': ['Cards', 'Tarjetas'],
  'section.previous.added': ['Added', 'Agregados'],
  'section.previous.removed': ['Deleted', 'Eliminados'],
  'section.current.added': ['Missing now', 'Faltan ahora'],
  'section.current.removed': ['New since this backup', 'Nuevos desde este respaldo'],
  'section.modified': ['Changed', 'Modificados'],
  'section.pinboard': ['Groups', 'Grupos'],
  'pinboard.added': ['added', 'agregado'],
  'pinboard.removed': ['deleted', 'eliminado'],
  'pinboard.modified': ['changed', 'modificado'],
  'field.title': ['title', 'título'],
  'field.content': ['content', 'contenido'],
  'field.group': ['group', 'grupo'],
  'field.favorite': ['favorite', 'favorito'],
  'field.pinned': ['pinned', 'fijado'],
  'field.order': ['order', 'orden'],
  'field.history': ['in the history', 'en el historial'],
  yes: ['yes', 'sí'],
  no: ['no', 'no'],
  emptyValue: ['none', 'ninguno'],
  firstBackup: ['First backup: this is everything it holds.', 'Primer respaldo: esto es todo lo que contiene.'],
  noChanges: ['No changes', 'Sin cambios'],
  selectAll: ['Select all: {section}', 'Seleccionar todo: {section}'],
  restore: ['Restore', 'Restaurar'],
  restoreCount: ['Restore {count}', 'Restaurar {count}'],
  removeCount: ['Remove {count}', 'Quitar {count}'],
  restoreAndRemove: ['Restore {restore} and remove {remove}', 'Restaurar {restore} y quitar {remove}'],
  removeTitle: ['Remove {count} newer items?', '¿Quitar {count} elementos nuevos?'],
  removeBody: ['They did not exist when this backup was made, and it does not hold them.', 'No existían cuando se hizo este respaldo, y él no los contiene.'],
  restored: ['Changes applied', 'Cambios aplicados'],
  revert: ['Revert everything…', 'Revertir todo…'],
  revertTitle: ['Revert everything to this backup?', '¿Revertir todo a este respaldo?'],
  revertBody: ['Items, groups and history go back to {date}.', 'Elementos, grupos e historial vuelven al {date}.'],
  revertSafe: ['The current state is backed up first, so you can undo this here.', 'Antes se respalda el estado actual, así que puedes deshacerlo aquí mismo.'],
  revertAction: ['Revert', 'Revertir'],
  reverted: ['Everything reverted', 'Todo revertido'],
  deleteBackup: ['Delete backup', 'Eliminar respaldo'],
  deleteBackupTitle: ['Delete this backup?', '¿Eliminar este respaldo?'],
  deleteBackupBody: ['It cannot be undone.', 'No se puede deshacer.'],
  deleteBackups: ['Delete all…', 'Eliminar todos…'],
  deleteBackupsTitle: ['Delete all the backups?', '¿Eliminar todos los respaldos?'],
  deleteBackupsBody: ['Your history and groups stay as they are. This cannot be undone.', 'Tu historial y tus grupos se quedan como están. No se puede deshacer.'],
  deleteBackupsAction: ['Delete all', 'Eliminar todos'],
  backupsDeleted: ['Backups deleted', 'Respaldos eliminados'],

  'error.not_packaged': ['Only the packaged app can open at login', 'Solo la app empaquetada puede abrir al iniciar sesión'],
  'error.login_item': ['macOS did not accept the change', 'macOS no aceptó el cambio'],
  'error.shortcut': ['Another app may be using that shortcut', 'Puede que otra app use ese atajo'],
  'error.store': ['The history could not be saved', 'No se pudo guardar el historial'],
  'error.io': ['A file could not be read or saved', 'No se pudo leer o guardar un archivo'],
  'error.other': ['Something went wrong', 'Algo salió mal'],
} satisfies Record<string, [string, string]>;

export type Key = keyof typeof messages;

class Language {
  current = $state<'en' | 'es'>('en');
}
export const language = new Language();

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const text = messages[key][language.current === 'es' ? 1 : 0];
  return text.replace(/\{(\w+)\}/g, (hole, name) => String(values[name] ?? hole));
}

const locale = () => (language.current === 'es' ? 'es-MX' : 'en');
export const number = (value: number) => value.toLocaleString(locale());

export const size = (bytes: number) => {
  const [value, unit] = bytes >= 1e9 ? [bytes / 1e9, 'GB'] : bytes >= 1e6 ? [bytes / 1e6, 'MB'] : [bytes / 1e3, 'KB'];
  return `${value.toLocaleString(locale(), { maximumFractionDigits: value < 10 ? 1 : 0 })} ${unit}`;
};

const date = (seconds: number, options: Intl.DateTimeFormatOptions) => new Date(seconds * 1000).toLocaleString(locale(), options);
export const longDate = (seconds: number) => date(seconds, { dateStyle: 'long', timeStyle: 'short' });
export const hour = (seconds: number) => date(seconds, { timeStyle: 'short' });
export function day(seconds: number): string {
  const start = (time: number) => new Date(time).setHours(0, 0, 0, 0);
  const past = Math.round((start(Date.now()) - start(seconds * 1000)) / 86_400_000);
  if (past === 0) return t('today');
  if (past === 1) return t('yesterday');
  return date(seconds, { weekday: 'long', day: 'numeric', month: 'long' });
}

const UNITS:[Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 31536000],
  ['month', 2592000],
  ['week', 604800],
  ['day', 86400],
  ['hour', 3600],
  ['minute', 60],
];

/** `seconds` is a Unix time. */
export function ago(seconds: number): string {
  const past = seconds - Date.now() / 1000;
  const unit = UNITS.find(([, size]) => Math.abs(past) >= size);
  if (!unit) return t('now');
  const format = new Intl.RelativeTimeFormat(locale(), { numeric: 'auto', style: 'short' });
  return format.format(Math.round(past / unit[1]), unit[0]);
}
