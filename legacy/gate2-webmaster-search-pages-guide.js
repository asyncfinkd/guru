/* Webmaster 3.1: page list comes from the selected project's Platform. */
const G2WM_SEARCH_PAGE_SECTIONS = Object.freeze([
  { id: "home", title: "Главная страница" },
  { id: "contacts", title: "Контакты" },
  { id: "commercial", title: "Коммерческие страницы (Категория)" },
  { id: "about", title: "О нас / история бренда" },
  { id: "blog", title: "Блог" },
]);
function g2wmSearchPages(workspace = state) {
  const pages = [];
  for (const page of megaPlatformAllPages(workspace)) {
    const section = page.group === "categories" || page.group === "fixed" && page.id === "catalog"
      ? "commercial" : page.group === "fixed" && ["home", "contacts", "about", "blog"].includes(page.id)
        ? page.id : "";
    if (!section) continue;
    const url = String(page.url || "").trim();
    let parsed = null;
    try { parsed = new URL(url); } catch (_) {}
    const editorUrl = parsed && ["tilda.cc", "www.tilda.cc"].includes(parsed.hostname.toLowerCase());
    const publicUrl = parsed && ["http:", "https:"].includes(parsed.protocol) && !editorUrl ? parsed.href : "";
    const anchor = Boolean(parsed?.hash);
    const type = page.group === "categories" ? "Категория"
      : page.id === "catalog" ? "Каталог"
      : page.id === "home" ? "Главная" : "Страница сайта";
    const name = String(page.name || "Страница").trim();
    const entry = { ...page, name, section, type, url, publicUrl, anchor, technical: false };
    pages.push(entry);
  }
  return pages.sort((left, right) => G2WM_SEARCH_PAGE_SECTIONS.findIndex(section => section.id === left.section) -
    G2WM_SEARCH_PAGE_SECTIONS.findIndex(section => section.id === right.section));
}

function g2wmSearchFingerprint(workspace = state) {
  return JSON.stringify([workspace?.project?.name || "", g2wPlatform(workspace),
    g2wmSearchPages(workspace).map(page => [page.group, page.id, page.name, page.url])]);
}

const G2WM_SEARCH_ACTIONS = Object.freeze([
  { id: "prepare", title: "А. Подготовить список страниц", required: true },
  { id: "open", title: "Б. Открыть Яндекс Вебмастер", required: true },
  { id: "verify", title: "Г. Проверить результат индексирования", required: true },
  { id: "history", title: "Д. Проверить последние изменения", required: false },
  { id: "search", title: "Е. Проверить через Поиск Яндекса", required: false },
  { id: "record", title: "Ж. Зафиксировать результаты", required: true },
]);
function g2wmSearchPageKey(page) { return `${page.group}:${page.id}`; }
function g2wmSearchChecks(action = "prepare", workspace = state) {
  const review = g2wmReviews(workspace).s31;
  return action === "prepare" ? review?.pageChecks || {} : review?.actionChecks?.[action] || {};
}
function g2wmSearchPageChecked(page, workspace = state, action = "prepare") {
  const saved = g2wmSearchChecks(action, workspace)[g2wmSearchPageKey(page)];
  return saved?.checked === true && saved.url === page.url && saved.name === page.name;
}
function g2wmSearchCheckedCount(pages = g2wmSearchPages(), workspace = state, action = "prepare") {
  const checks = g2wmSearchChecks(action, workspace);
  return pages.filter(page => {
    const saved = checks[g2wmSearchPageKey(page)];
    return saved?.checked === true && saved.url === page.url && saved.name === page.name;
  }).length;
}
function g2wmSearchCanComplete(workspace = state) {
  const pages = g2wmSearchPages(workspace);
  return pages.length > 0 && pages.some(page => page.group === "fixed" && page.id === "home" && page.publicUrl) &&
    G2WM_SEARCH_ACTIONS.filter(action => action.required).every(action =>
      g2wmSearchCheckedCount(pages, workspace, action.id) === pages.length);
}
function g2wmSearchHasProgress(workspace = state) {
  const pages = g2wmSearchPages(workspace);
  return G2WM_SEARCH_ACTIONS.some(action => g2wmSearchCheckedCount(pages, workspace, action.id) > 0);
}
function g2wmSearchFilter(page, pages) {
  if (!page.publicUrl) return "";
  const parsed = new URL(page.publicUrl);
  const path = parsed.pathname.replace(/^\/+|\/+$/g, "") + parsed.search;
  if (!path || pages.filter(item => item.publicUrl && item.publicUrl.includes(path)).length !== 1)
    return page.publicUrl;
  return path;
}

function g2wmSearchPagesHtml(pages, workspace = state, action = "prepare") {
  const checked = g2wmSearchCheckedCount(pages, workspace, action);
  const disabled = g2ServiceBlockApplicability(G2WM_CONFIG, "", workspace) === "not_needed";
  const actionDef = G2WM_SEARCH_ACTIONS.find(item => item.id === action);
  const check = page => `<label class="g2wm-search-check"><input type="checkbox" data-g2wm-search-check data-g2wm-search-action="${action}" data-g2wm-url-group="${escapeAttr(page.group)}" data-g2wm-url-id="${escapeAttr(page.id)}" aria-label="${escapeAttr(actionDef.title)} — выполнено: ${escapeAttr(page.name)}" ${g2wmSearchPageChecked(page, workspace, action) ? "checked" : ""} ${disabled ? "disabled" : ""}><span>Выполнено</span></label>`;
  if (action !== "prepare") {
    let previousSection = "";
    const rows = pages.map(page => {
      const detail = action === "search" && page.publicUrl ? `url:${page.publicUrl}` : page.publicUrl || page.url;
      const group = page.section === "commercial" && previousSection !== "commercial"
        ? `<li class="g2wm-search-group-label">${escapeHtml(G2WM_SEARCH_PAGE_SECTIONS[2].title)}</li>` : "";
      previousSection = page.section;
      return `${group}<li data-g2wm-page-group="${escapeAttr(page.group)}" data-g2wm-page-id="${escapeAttr(page.id)}" data-g2wm-page-section="${escapeAttr(page.section)}"><span><strong>${escapeHtml(page.name)}</strong><small>${detail ? escapeHtml(detail) : "URL не заполнен"}</small></span>${check(page)}</li>`;
    }).join("");
    return `<section class="g2wm-search-stage" data-g2wm-search-pages data-g2wm-search-action="${action}"><h5>Страницы выбранного проекта для проверки</h5>
      <p>${escapeHtml(actionDef.title)}${actionDef.required ? "" : " · при необходимости"}</p>
      <p data-g2wm-search-progress>Выполнено для ${checked} из ${pages.length} страниц</p>
      <details><summary>Показать страницы и отметки</summary><ul>${rows}</ul></details></section>`;
  }
  let previousSection = "";
  const rows = pages.map(page => {
    const address = `<div class="g2wm-search-address">${page.publicUrl
      ? `<a href="${escapeAttr(page.publicUrl)}" target="_blank" rel="noopener noreferrer">${escapeHtml(page.url)}</a>`
      : `<span>${page.url ? escapeHtml(page.url) : "URL не заполнен"}</span> <button type="button" data-g2wm-platform-url data-g2wm-url-group="${escapeAttr(page.group)}" data-g2wm-url-id="${escapeAttr(page.id)}">Открыть Платформу →</button>`}</div>`;
    const goal = page.technical ? "Определить, должна ли быть в поиске"
      : page.anchor ? "Определить основной URL"
      : page.publicUrl ? "Проверить опубликованный адрес" : "Проверить публикацию; при необходимости указать URL";
    const filter = g2wmSearchFilter(page, pages);
    const group = page.section === "commercial" && previousSection !== "commercial"
      ? `<tr class="g2wm-search-group-row"><th colspan="6">${escapeHtml(G2WM_SEARCH_PAGE_SECTIONS[2].title)}</th></tr>` : "";
    previousSection = page.section;
    return `${group}<tr data-g2wm-page-group="${escapeAttr(page.group)}" data-g2wm-page-id="${escapeAttr(page.id)}" data-g2wm-page-section="${escapeAttr(page.section)}"><td data-label="Страница">${escapeHtml(page.name)}</td><td data-label="Тип">${escapeHtml(page.type)}</td><td data-label="Адрес">${address}</td><td data-label="Фильтр">${filter ? `<code>${escapeHtml(filter)}</code>` : "После заполнения URL"}</td><td data-label="Что сверить">${escapeHtml(goal)}</td><td data-label="Действие">${check(page)}</td></tr>`;
  }).join("");
  return `<section class="g2wm-indexing-urls" data-g2wm-search-pages data-g2wm-search-action="prepare"><h5>Страницы выбранного проекта для проверки</h5>
    <p data-g2wm-search-progress>Выполнено для ${checked} из ${pages.length} страниц</p>
    <div class="g2wm-indexing-table-scroll"><table><thead><tr><th>Страница</th><th>Тип</th><th>Адрес</th><th>Строка для фильтра</th><th>Что сверить</th><th>Действие</th></tr></thead><tbody>${rows}</tbody></table></div>
    <p>Список берётся из Платформы выбранного проекта: главная страница, контакты, коммерческие страницы (каталог и категории), «О нас» и блог. Отмечайте «Выполнено» после действия для каждой страницы; если URL отсутствует, сначала выясните, опубликована ли она. Для завершения шага нужны отметки в подготовке, открытии Вебмастера, проверке результата и фиксации. История изменений и Поиск Яндекса используются при необходимости.</p></section>`;
}

function g2wmSearchGuideHtml(workspace = state) {
  const pages = g2wmSearchPages(workspace);
  let markdown = G2WM_SEARCH_PAGES_MARKDOWN;
  markdown = markdown.replace("### Б. Настроить с нуля, если отсутствует", "G2WM_CYCLE_PREPARE\n\nG2WM_CYCLE_OPEN\n\nG2WM_CYCLE_VERIFY\n\nG2WM_CYCLE_HISTORY\n\n### Б. Настроить с нуля, если отсутствует");
  markdown = markdown.replace("## 3. Сверка (инструкция)", "G2WM_CYCLE_SEARCH\n\nG2WM_CYCLE_RECORD\n\n## 3. Сверка (инструкция)");
  let html = g2muVerbatimMarkdownHtml(markdown, "g2wm-search-copy", true);
  for (const action of G2WM_SEARCH_ACTIONS)
    html = html.replace(`<p>G2WM_CYCLE_${action.id.toUpperCase()}</p>`, g2wmSearchPagesHtml(pages, workspace, action.id));
  return html;
}
