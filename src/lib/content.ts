/** Guesses what a text is, so its card can show it better. Nothing is downloaded. */
export type Look = 'color' | 'code' | 'short' | 'text';

const COLOR = /^(#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})|(rgb|hsl)a?\([\d\s.,%/]+(deg)?[\d\s.,%/]*\)|(oklch|oklab|lab|lch)\([\d\s.,%/-]+\))$/i;
const COMMAND = /^(\$ )?(sudo|git|npm|npx|pnpm|yarn|bun|cargo|docker|kubectl|curl|brew|cd|ls|ssh|python3?|pip|make|swift|go|node|chmod|mkdir|export|SELECT|INSERT|UPDATE|DELETE|CREATE|ALTER)\s+\S/;
/** Signs that a line is code. Any of them is enough. */
const CODE_LINE = [
  /[;{}]$|=>/,
  /^\s*(\/\/|\/\*|<\/?[a-z][\w-]*[\s>])/,
  /^\s*(import|export|const|let|var|function|func|fn|class|struct|def|return|if|for|while|public|private|package|use|type|interface|enum|async)\b.*[({:;=]/,
  /^\s*[\w$.]+\(.*\)$/,
  /^\s*"[\w-]+":\s+\S+,?$/,
  /^\s*(FROM|WHERE|GROUP BY|ORDER BY|LIMIT|SET|VALUES|(LEFT |INNER )?JOIN)\s+\S/,
];

export function look(text: string): Look {
  const trimmed = text.trim();
  if (COLOR.test(trimmed)) return 'color';
  if (isCode(trimmed)) return 'code';
  return trimmed.length <= 70 && trimmed.split('\n').length <= 3 ? 'short' : 'text';
}

function isCode(text: string): boolean {
  const lines = text.split('\n').filter((line) => line.trim());
  if (lines.length === 1 && COMMAND.test(text)) return !/[.?!]$/.test(text);
  if (/^[{[][\s\S]*[}\]]$/.test(text) && /[":,]/.test(text)) return true;
  if (/^<[\w!?][\s\S]*>$/.test(text)) return true;
  const hits = lines.filter((line) => COMMAND.test(line) || CODE_LINE.some((sign) => sign.test(line.trimEnd()))).length;
  return hits / lines.length >= (lines.length === 1 ? 1 : 0.35);
}

export type Token = [type: 'comment' | 'string' | 'number' | 'keyword' | 'function' | 'tag' | '', text: string];

const TOKENS = new RegExp(
  [
    /(?<comment>\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|<!--[\s\S]*?(?:-->|$)|#\s[^\n]*|--\s[^\n]*)/,
    /(?<string>"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)/,
    /(?<number>\b\d[\d_.]*(?:px|rem|em|ms|s|%)?\b|#[\da-fA-F]{3,8}\b)/,
    /(?<keyword>\b(?:import|export|from|const|let|var|function|func|fn|class|struct|enum|interface|type|def|return|if|else|for|while|in|of|match|switch|case|break|continue|public|private|static|async|await|new|self|this|try|catch|throw|use|mod|pub|impl|package|true|false|null|nil|None|undefined|SELECT|FROM|WHERE|INSERT|INTO|VALUES|UPDATE|SET|DELETE|CREATE|TABLE|JOIN|LEFT|INNER|ON|AND|OR|NOT|ORDER|GROUP|BY|LIMIT|AS)\b)/,
    /(?<tag><\/?[a-zA-Z][\w-]*)/,
    /(?<function>\b[a-zA-Z_$][\w$]*(?=\())/,
  ]
    .map((part) => part.source)
    .join('|'),
  'g',
);

/** Good enough to color a preview in any language. */
export function tokens(code: string): Token[] {
  const found: Token[] = [];
  let at = 0;
  for (const match of code.matchAll(TOKENS)) {
    if (match.index > at) found.push(['', code.slice(at, match.index)]);
    const [type] = Object.entries(match.groups!).find(([, text]) => text !== undefined)!;
    found.push([type as Token[0], match[0]]);
    at = match.index + match[0].length;
  }
  if (at < code.length) found.push(['', code.slice(at)]);
  return found;
}

/** What people look for in an address, and the rest. */
export function linkParts(address: string): { site: string; rest: string } {
  try {
    const url = new URL(address);
    if (url.protocol === 'mailto:') return { site: decodeURIComponent(url.pathname), rest: '' };
    const rest = url.pathname + url.search + url.hash;
    return { site: url.host.replace(/^www\./, ''), rest: rest === '/' ? '' : readable(rest) };
  } catch {
    return { site: address, rest: '' };
  }
}

function readable(path: string): string {
  try {
    return decodeURI(path);
  } catch {
    return path;
  }
}

export const fileName = (path: string) => path.replace(/\/$/, '').split('/').pop() || path;
