import assert from 'node:assert/strict';
import { readFile, writeFile } from 'node:fs/promises';
import i18next from 'i18next';

// Generate actual i18next output, not duplicated translations, for the Rust
// adapter's exhaustive parity test. The corpus is a temporary test artifact.
const output = process.env.GURU_I18N_REFERENCE_CASES;
assert(output, 'Set GURU_I18N_REFERENCE_CASES to an output JSON file');
const ru = JSON.parse(
  await readFile(
    new URL('../../../packages/content/locales/ru.json', import.meta.url),
    'utf8',
  ),
);
await i18next.init({
  lng: 'ru',
  fallbackLng: 'ru',
  resources: { ru: { translation: ru } },
  interpolation: { escapeValue: false },
});
const cases = [];
const pluralRoots = new Set();
function add(key, params = {}) {
  const { count, defaultValue, returnObjects, ...args } = params;
  cases.push({
    key,
    args,
    ...(count === undefined ? {} : { count }),
    ...(defaultValue === undefined ? {} : { defaultValue }),
    ...(returnObjects ? { returnObjects } : {}),
    expected: i18next.t(key, params),
  });
}
function visit(value, key) {
  if (typeof value === 'string') {
    const args = Object.fromEntries(
      [...value.matchAll(/{{\s*([^}]+?)\s*}}/g)].map(([, name]) => [
        name,
        name === 'count' ? 22 : 'Синтетическое <значение>&',
      ]),
    );
    add(key, args);
    if (/_(one|few|many|other)$/.test(key)) {
      pluralRoots.add(key.replace(/_(one|few|many|other)$/, ''));
    }
  } else if (Array.isArray(value)) {
    add(key, { returnObjects: true });
    value.forEach((item, index) => visit(item, `${key}.${index}`));
  } else if (value && typeof value === 'object') {
    for (const [name, item] of Object.entries(value)) {
      visit(item, key ? `${key}.${name}` : name);
    }
  }
}
visit(ru, '');
for (const root of pluralRoots) {
  if (
    ['one', 'few', 'many', 'other'].every((suffix) =>
      i18next.exists(`${root}_${suffix}`),
    )
  ) {
    for (const count of [
      0, 1, 2, 5, 11, 14, 21, 22, 101, -21, 1.5, 1.0001, 1.9999,
    ]) {
      add(root, { count, value: '22' });
    }
  }
}
add('auth', { returnObjects: true });
add('missing.translation', {
  defaultValue: '{{name}}',
  name: '$t(auth.login)',
});
add('missing.translation', { defaultValue: [], returnObjects: true });
await writeFile(output, JSON.stringify(cases));
console.log(`Generated ${cases.length} i18next reference cases`);
