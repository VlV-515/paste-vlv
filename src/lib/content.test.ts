import { describe, expect, it } from 'vitest';
import { fileName, linkParts, look, tokens } from './content';

describe('look', () => {
  it.each(['#E6B450', '#fff', 'rgb(230, 180, 80)', 'hsl(40deg 75% 61%)', 'oklch(0.8 0.12 85)'])('sees a color in %s', (text) =>
    expect(look(text)).toBe('color'),
  );
  it.each([
    'const total = items.reduce((sum, item) => sum + item.price, 0);',
    '{\n  "name": "demo",\n  "port": 3000\n}',
    'git rebase --onto main feature',
    'SELECT id, name FROM customers WHERE active = 1',
    'SELECT customer, SUM(total)\nFROM orders\nGROUP BY customer\nLIMIT 10;',
    'fn main() {\n    println!("hi");\n}',
    '<div class="card">\n  <p>Hi</p>\n</div>',
    'def area(r):\n    return 3.14 * r ** 2',
  ])('sees code in %s', (text) => expect(look(text)).toBe('code'));
  it.each([
    'Milk, eggs and bread',
    'Go to the store before 6.',
    'Reunión el martes a las 10:00',
    '#hashtag',
    'Hola:\nmañana paso por el paquete\ngracias',
  ])('sees plain text in %s', (text) => expect(look(text)).toBe('short'));
  it('tells long texts apart', () => expect(look('A long paragraph about nothing. '.repeat(5))).toBe('text'));
});

describe('tokens', () => {
  it('colors the parts and loses nothing', () => {
    const code = 'const a = sum("x", 12); // done\n# note';
    const found = tokens(code);
    expect(found.map(([, text]) => text).join('')).toBe(code);
    expect(found.filter(([type]) => type)).toEqual([
      ['keyword', 'const'],
      ['function', 'sum'],
      ['string', '"x"'],
      ['number', '12'],
      ['comment', '// done'],
      ['comment', '# note'],
    ]);
  });
});

it('splits addresses', () => {
  expect(linkParts('https://www.example.com/a/b?q=1')).toEqual({ site: 'example.com', rest: '/a/b?q=1' });
  expect(linkParts('https://example.com/')).toEqual({ site: 'example.com', rest: '' });
  expect(linkParts('mailto:ana@example.com')).toEqual({ site: 'ana@example.com', rest: '' });
  expect(linkParts('not an address')).toEqual({ site: 'not an address', rest: '' });
  expect(linkParts('https://example.com/%E0%A4%A')).toEqual({ site: 'example.com', rest: '/%E0%A4%A' });
});

it('names files and folders', () => {
  expect(fileName('/demo/report.pdf')).toBe('report.pdf');
  expect(fileName('/demo/photos/')).toBe('photos');
});
