/** «Из названия» in «Платформа» (docs/domain/01-gates-0-2.md). Pure, no IO. */

const LETTERS: Record<string, string> = {
  а: 'a',
  б: 'b',
  в: 'v',
  г: 'g',
  д: 'd',
  е: 'e',
  ё: 'yo',
  ж: 'zh',
  з: 'z',
  и: 'i',
  й: 'j',
  к: 'k',
  л: 'l',
  м: 'm',
  н: 'n',
  о: 'o',
  п: 'p',
  р: 'r',
  с: 's',
  т: 't',
  у: 'u',
  ф: 'f',
  х: 'kh',
  ц: 'c',
  ч: 'ch',
  ш: 'sh',
  щ: 'shch',
  ъ: '',
  ы: 'y',
  ь: '',
  э: 'eh',
  ю: 'yu',
  я: 'ya',
};

/** Lower-case, Cyrillic transliterated, anything but `a-z0-9` → `-`, collapsed and trimmed. */
export function urlSlug(name: string): string {
  return [...name.normalize('NFC').toLocaleLowerCase('ru-RU')]
    .map((ch) =>
      Object.hasOwn(LETTERS, ch) ? LETTERS[ch] : /[a-z0-9]/.test(ch) ? ch : '-',
    )
    .join('')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '');
}

function origin(homeUrl: string): string {
  try {
    const url = new URL(homeUrl);
    return url.protocol === 'http:' || url.protocol === 'https:'
      ? url.origin
      : '';
  } catch {
    return '';
  }
}

/**
 * `<site origin>/<slug>` (or `/<slug>` without a valid site URL); `-2`, `-3`… when another page already has it.
 * Empty when the name gives no slug.
 */
export function seoUrlFromName(
  name: string,
  homeUrl: string,
  occupied: string[],
): string {
  const slug = urlSlug(name);
  if (!slug) return '';
  const base = origin(homeUrl);
  const address = (path: string) => (base ? `${base}/${path}` : `/${path}`);
  const key = (value: string) => {
    try {
      const url = new URL(value, base || 'https://seo-address.invalid/');
      return `${url.origin}${url.pathname.replace(/\/+$/, '')}`;
    } catch {
      return value;
    }
  };
  const taken = new Set(occupied.filter((u) => u.trim()).map(key));
  let candidate = address(slug);
  for (let suffix = 2; taken.has(key(candidate)); suffix += 1)
    candidate = address(`${slug}-${suffix}`);
  return candidate;
}
