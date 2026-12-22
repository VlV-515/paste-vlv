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

const UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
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
