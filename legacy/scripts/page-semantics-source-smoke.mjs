import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const source = readFileSync(process.env.GURU_PAGE_SEMANTICS_SOURCE ||
  new URL('../page-semantics.js', import.meta.url), 'utf8');
const app = readFileSync(new URL('../app.js', import.meta.url), 'utf8');
const fn = (text, name) => {
  const start = text.indexOf(`function ${name}(`);
  const end = text.indexOf('\n}', start) + 2;
  assert(start >= 0 && end > start, name);
  return text.slice(start, end);
};
const approved = 'Льняное платье ручной работы с ботанической вышивкой для летнего отдыха';
const row = { id: 'page-a', catalogItemIdV189: 'product-a', name: 'Карточка товара',
  h1: '', title: 'Платье из льна', description: '', offer: '', finalCta: '',
  contextFields: {
    productHeroShortDescriptionV254: '',
    productDeliveryGuaranteeCardsV255: [{ id: 'condition-1',
      title: 'Бережная доставка', description: 'Надёжная упаковка для каждой посылки' }],
    productReviewsV514: Array.from({ length: 51 }, (_item, index) => ({
      id: `review-${index}`, text: index === 50 ? 'Мягкая фактура и аккуратные швы' : '' })),
    productCardHeroShortDescriptionV254: 'product-card-hero-short-description-v254',
    productFinalCtaDestinationV514: 'Попап BF502N с формой',
    legacyPageItemsV253: { archivedText: 'Старый архивный текст' },
    catalogProductCardsV516: { 'product-b': { description: 'Чужой товар из другого продукта' } },
    seoKeywords: 'вручную введённый запрос',
  } };
const workspace = { project: { catalogItemsV189: [
  { id: 'product-a', name: 'Платье из льна' }, { id: 'product-b', name: 'Чужой товар' },
] } };
const context = vm.createContext({ state: workspace,
  guruV185Text: value => String(value ?? '').trim(),
  guruV185ProductById: () => null,
  guruCategoryDescriptionV1: () => '',
  guruV194Product: id => workspace.project.catalogItemsV189.find(item => item.id === id),
  guruProductHeroFieldValueV1: (page, kind, key) =>
    kind === 'row' ? page[key] || workspace.project.catalogItemsV189[0].name
      : page.contextFields?.[key] || approved,
  guruV247KeywordText: value => typeof value === 'string' ? value : value?.value || '',
});
vm.runInContext(app.slice(app.indexOf('const GURU_GATE0_KEYWORD_STOP_WORDS_V247 ='),
  app.indexOf('function guruV247KeywordFingerprint(')) + '\n' +
  fn(app, 'guruV247KeywordCandidates') + '\n' +
  fn(source, 'guruPageSemanticsSourceV1') + '\n' +
  (source.includes('function guruPageSemanticsCandidatesV1(')
    ? fn(source, 'guruPageSemanticsCandidatesV1') : ''), context);
const snapshot = page => context.guruPageSemanticsSourceV1({ id: 'card-24' }, page);
const initial = JSON.stringify({ row, workspace });
const original = snapshot(row);
const texts = original.texts.join('\n');
const longText = `${'Платье из льна. '.repeat(260)}Рельефная вышивка из редких нитей`;
const longRow = structuredClone(row);
longRow.contextFields.productHeroShortDescriptionV254 = longText;
const long = snapshot(longRow);
if (process.env.GURU_PAGE_SEMANTICS_REPRO_ONLY === '1') {
  const evidence = { inheritedDescriptionMissing: !texts.includes(approved),
    longDescriptionMissing: !long.texts.includes(longText),
    technicalDestinationIncluded: texts.includes('Попап BF502N с формой'),
    unrelatedProductIncluded: texts.includes('Чужой товар из другого продукта') };
  assert(Object.values(evidence).every(Boolean), JSON.stringify(evidence));
  console.log(JSON.stringify(evidence, null, 2));
  process.exit(0);
}
assert(texts.includes(approved), 'approved description displayed by hero was not analyzed');
assert(!texts.includes('Карточка товара'), 'template title became a keyword source');
assert(original.fields[0].field === 'product.hero.description');
assert(texts.includes('Надёжная упаковка для каждой посылки'));
assert(texts.includes('Мягкая фактура и аккуратные швы'), '51st review was truncated');
assert(!texts.includes('Попап BF502N с формой'));
assert(!texts.includes('product-card-hero-short-description-v254'));
assert(!texts.includes('Старый архивный текст'));
assert(!texts.includes('Чужой товар из другого продукта'));
assert(!texts.includes('вручную введённый запрос'));
assert(long.texts.includes(longText), 'description over 4000 characters was omitted');
assert(!long.texts.includes(approved), 'page override was mixed with hidden approved description');
const generated = context.guruPageSemanticsCandidatesV1(original, [], 30);
assert(generated.some(value => value.includes('льняное платье')),
  'visible description did not contribute a candidate');
assert(generated.length <= 30);
assert.equal(JSON.stringify({ row, workspace }), initial, 'analysis source modified page or project');
console.log('PASS: inherited/local descriptions, long text, nested content, 51st review, relevant candidates, metadata isolation and read-only source');
