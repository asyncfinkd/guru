/* Gate 2 company Yandex workspace. Source records and readiness remain intact. */
const G2Y_COMPANY_GROUPS = Object.freeze([
  {
    title: "Метрика",
    units: [
      { id: "metrika", selector: '[data-g2mu-block]' },
    ],
  },
  {
    title: "Поиск и карты",
    units: [
      { id: "webmaster", selector: '[data-g2sb-id="company-webmaster"]' },
      { id: "business", selector: '[data-g2sb-id="company-yandex-business"]' },
    ],
  },
  {
    title: "Реклама",
    units: [
      { id: "direct", selector: '[data-g2sb-id="company-yandex-direct"]' },
    ],
  },
]);

let g2yCompanyObserver = null;
const g2yAuditMarkup = new WeakMap();
function g2yCompanyStatus(node) {
  const header = node?.querySelector(":scope > summary, :scope > button");
  const badge = header?.querySelector("[data-status], .status-pill");
  if (!badge) return "not_started";
  return badge.dataset.status || [...badge.classList]
    .find(name => name.startsWith("status-") && name !== "status-pill")?.slice(7) || "not_started";
}
function g2yCompanyRefreshSummary(group) {
  const statuses = [...group.querySelectorAll("[data-g2y-unit]")].map(g2yCompanyStatus);
  const skipped = statuses.filter(status => ["not_needed", "not_required"].includes(status)).length;
  const ready = statuses.filter(status => status === "ready").length;
  const count = statuses.length - skipped;
  const summary = group.querySelector("[data-g2y-summary]");
  if (summary) summary.textContent = `${ready} из ${count} разделов готово${skipped ? ` · ${skipped} не требуется` : ""}`;
}
function g2yCompanyAuditHtml(group) {
  const text = escapeHtml;
  const dashboard = group.querySelector('[data-g2y-audit]');
  const unit = id => group.querySelector(`[data-g2y-unit="${id}"]`);
  const skipped = id => ['not_needed', 'not_required'].includes(g2yCompanyStatus(unit(id)));
  const go = (id, label, step = '') => `<button type="button" class="small-btn" data-g2y-audit-open="${id}" data-g2y-audit-step="${step}">${text(label)}</button>`;
  const ui = g2wmOauthUi(), api = g2wmSetupApiCurrent(), reports = api?.reports;
  const counterId = g2MetrikaCompanyCounterV374();
  const observation = g2wmDiagnosticCurrent() ? g2wmPageObservation() : null;
  const ids = observation?.pages?.find(page => page.input === ui.target)?.facts?.metrikaCounterIds;
  const metrika = !counterId ? 'Укажите ID счётчика проекта в Метрике.'
    : ids?.includes(counterId) ? `ID ${counterId} найден в HTML главной страницы. Приём событий и работу целей этот источник не подтверждает.`
    : ids?.length ? `В HTML главной найден другой ID (${ids.join(', ')}). Сверьте счётчик в настройках сайта и в GURU.`
    : Array.isArray(ids) ? 'ID счётчика не найден в опубликованном HTML. Проверьте установку или загрузку через менеджер тегов.'
    : 'Сверка ID по опубликованной главной ещё не выполнена.';
  const missing = G2WM_READINESS_STEPS.filter(step => g2wmStepStatus(step.id) !== 'ready');
  const next = missing[0]?.id;
  const access = ({
    authorization_required: 'Подключите Яндекс ID к этому проекту.',
    authorization_revoked: 'Подключите Яндекс ID заново.',
    host_not_found: 'Добавьте основной адрес сайта в выбранный аккаунт Вебмастера.',
    host_not_verified: 'Подтвердите права на сайт в Вебмастере.',
    permission_missing: 'Выдайте приложению доступ к данным Вебмастера.',
    rate_limit: 'Яндекс ограничил частоту запросов. Повторите проверку позже.',
  })[api?.error] || (api?.error ? 'API Вебмастера не ответил. Повторите проверку подключения.' : '');
  const diagnostics = reports?.diagnostics;
  const names = {
    CONNECT_FAILED: 'Робот не может подключиться к сайту', DISALLOWED_IN_ROBOTS: 'Обход закрыт в robots.txt',
    DNS_ERROR: 'Ошибка DNS', MAIN_PAGE_ERROR: 'Ошибка главной страницы', SSL_CERTIFICATE_ERROR: 'Ошибка сертификата HTTPS',
    NO_SITEMAPS: 'Яндекс не нашёл Sitemap', ERRORS_IN_SITEMAPS: 'Яндекс нашёл ошибки в Sitemap',
    ERROR_IN_ROBOTS_TXT: 'Яндекс нашёл ошибки в robots.txt', URL_ALERT_4XX: 'Яндекс получил HTTP 4xx',
    URL_ALERT_5XX: 'Яндекс получил HTTP 5xx',
  };
  const issues = diagnostics?.status === 'data'
    ? (diagnostics.issues?.length ? `<ul>${diagnostics.issues.map(issue => `<li>${text(names[issue.code] || issue.code)}${issue.severity ? ' · ' + text(issue.severity) : ''}</li>`).join('')}</ul>` : '')
      + (diagnostics.incomplete ? '<p>По части диагностик Яндекс не вернул результат.</p>' : diagnostics.issues?.length ? '' : '<p>Яндекс не сообщил об активных проблемах.</p>')
    : '<p>Диагностику сайта из Яндекса получить не удалось.</p>';
  const maps = reports?.sitemaps;
  const sitemap = maps?.status === 'data'
    ? `<p>Sitemap обнаружено Яндексом: ${maps.files.length}${maps.incomplete ? ' · список неполный' : ''}.</p>${
      maps.files.length ? `<ul>${maps.files.map(file => `<li>${text(file.url)} · ${file.checkedAt
        ? 'прочитан ' + text(new Date(file.checkedAt).toLocaleString('ru-RU')) : 'чтение не подтверждено'}${file.errors === null ? '' : ' · ошибок ' + text(String(file.errors))}</li>`).join('')}</ul>` : ''}`
    : '<p>Список Sitemap из Яндекса получить не удалось.</p>';
  const button = dashboard.querySelector('[data-g2y-audit-run]');
  button.disabled = ui.setupAuditRunning || ui.pending || Boolean(g2wmDiagnosticPending) || !ui.target || skipped('webmaster');
  button.textContent = ui.setupAuditRunning ? 'Проверяю Яндекс…' : 'Проверить Яндекс';
  dashboard.setAttribute('aria-busy', String(!!ui.setupAuditRunning));
  return `<ul class="g2y-audit-results">
    <li><strong>Вебмастер.</strong> ${skipped('webmaster') ? 'Не требуется по Gate 0.' : !ui.target ? 'Укажите основной адрес сайта в Паспорте проекта.' :
      `${G2WM_READINESS_STEPS.length - missing.length} из ${G2WM_READINESS_STEPS.length} шагов готовы.${access ? ' ' + text(access) : ''}
      ${next ? go('webmaster', 'Открыть ' + missing[0].number + ' «' + missing[0].title + '»', next) : go('webmaster', 'Открыть Вебмастер')}`}
      ${reports ? `<p>API Вебмастера · ${text(new Date(api.checkedAt).toLocaleString('ru-RU'))}.${g2wmSetupSitemapIssue(api) ? ' Требуется сверка Sitemap.' : ''}</p><details data-ui-keeper-key="g2y:audit-api"><summary>Диагностика и Sitemap из API Яндекса</summary>${issues}${sitemap}<a href="https://webmaster.yandex.ru/" target="_blank" rel="noopener noreferrer">Открыть Яндекс Вебмастер ↗</a></details>` : ''}</li>
    <li><strong>Метрика.</strong> ${skipped('metrika') ? 'Не требуется по Gate 0.' : text(metrika) + ' ' + go('metrika', 'Открыть Метрику')}</li>
    <li><strong>Яндекс Бизнес.</strong> ${skipped('business') ? 'Не требуется по Gate 0.' : `${text(g2wmLabel(g2yCompanyStatus(unit('business'))))} по данным GURU. Доступ к кабинету через локальный API отсутствует. ${go('business', 'Открыть Яндекс Бизнес')}`}</li>
    <li><strong>Яндекс Директ.</strong> ${skipped('direct') ? 'Не требуется по Gate 0.' : `${text(g2wmLabel(g2yCompanyStatus(unit('direct'))))} по данным GURU. Локальный источник для проверки кабинета не подключён. ${go('direct', 'Открыть Яндекс Директ')}`}</li>
  </ul>`;
}

function g2yCompanyRefreshAudit(group = document.querySelector('[data-g2y-company]')) {
  const results = group?.querySelector('[data-g2y-audit-results]');
  if (!results) return;
  const html = g2yCompanyAuditHtml(group);
  if (g2yAuditMarkup.get(results) === html) return;
  const expanded = results.querySelector('details')?.open;
  results.innerHTML = html;
  g2yAuditMarkup.set(results, html);
  if (expanded && results.querySelector('details')) results.querySelector('details').open = true;
}

document.addEventListener('click', event => {
  const run = event.target.closest?.('[data-g2y-audit-run]');
  if (run) {
    if (!run.disabled) void g2wmSetupAuditRun();
    return;
  }
  const link = event.target.closest?.('[data-g2y-audit-open]');
  if (!link) return;
  const unit = link.closest('[data-g2y-company]')?.querySelector(`[data-g2y-unit="${CSS.escape(link.dataset.g2yAuditOpen)}"]`);
  if (!unit) return;
  unit.open = true;
  const row = link.dataset.g2yAuditStep && unit.querySelector(`[data-g2wm-step="${CSS.escape(link.dataset.g2yAuditStep)}"]`);
  if (row) row.closest('details[data-g2wm-section]').open = true;
  const target = row?.querySelector('.g2mu-step-heading h5') || unit.querySelector(':scope > summary, :scope > button');
  if (row && target) target.tabIndex = -1;
  target?.focus({ preventScroll: true });
  (row || unit).scrollIntoView({ block: 'start' });
});

function g2yCompanyMount() {
  const scope = document.querySelector('.g2w-workspace [data-g2w-scope="company"]');
  if (!scope) {
    g2yCompanyObserver?.disconnect();
    g2yCompanyObserver = null;
    return;
  }
  const existing = scope.querySelector(":scope > [data-g2y-company]");
  if (existing) {
    g2yCompanyRefreshAudit(existing);
    return;
  }
  g2yCompanyObserver?.disconnect();
  g2yCompanyObserver = null;
  if (G2Y_COMPANY_GROUPS.flatMap(item => item.units)
    .filter(item => item.id !== "metrika")
    .some(item => !scope.querySelector(item.selector))) return;
  if (typeof g2muMount === "function") g2muMount(scope);
  const units = G2Y_COMPANY_GROUPS.flatMap(group => group.units);
  const found = new Map(units.map(unit => [unit.id, scope.querySelector(unit.selector)]));
  // A partial shell would make one of the original tools disappear from the
  // intended hierarchy. Leave the ordinary blocks intact until all exist.
  if ([...found.values()].some(node => !node)) return;

  const group = document.createElement("details");
  group.className = "g2y-company";
  group.dataset.g2yCompany = "";
  group.dataset.uiKeeperKey = "g2y:company";
  group.open = true;
  group.setAttribute("aria-labelledby", "g2y-company-title");
  group.innerHTML = `<summary class="g2y-company-header">
    <div><h3 id="g2y-company-title">Яндекс</h3><p>Аналитика, поиск, карты и реклама</p></div>
    <span data-g2y-summary aria-live="polite"></span>
  </summary>
  <section class="g2y-audit" data-g2y-audit aria-label="Проверка Яндекса">
    <button type="button" class="btn secondary" data-g2y-audit-run>Проверить Яндекс</button>
    <div data-g2y-audit-results aria-live="polite"></div>
  </section>`;
  found.get("metrika").insertAdjacentElement("beforebegin", group);
  for (const definition of G2Y_COMPANY_GROUPS) {
    const section = document.createElement("section");
    section.className = "g2y-company-section";
    const header = document.createElement("div");
    header.className = "g2y-company-section-header";
    const title = document.createElement("h4");
    title.textContent = definition.title;
    header.append(title);
    section.append(header);
    for (const unit of definition.units) {
      const node = found.get(unit.id);
      node.dataset.g2yUnit = unit.id;
      section.append(node);
    }
    group.append(section);
  }

  const metrikaLink = document.createElement("a");
  metrikaLink.dataset.g2yServiceLink = "";
  metrikaLink.href = "https://metrika.yandex.ru/";
  metrikaLink.target = "_blank";
  metrikaLink.rel = "noopener noreferrer";
  metrikaLink.textContent = "Открыть Метрику ↗";
  found.get("metrika").querySelector(":scope > summary .g2step-heading-actions").append(metrikaLink);

  const observer = new MutationObserver(() => {
    g2yCompanyRefreshSummary(group);
    g2yCompanyRefreshAudit(group);
  });
  for (const node of found.values()) {
    const header = node?.querySelector(":scope > summary, :scope > button");
    if (header) observer.observe(header, { subtree: true, attributes: true,
      attributeFilter: ["class", "data-status"], childList: true, characterData: true });
  }
  g2yCompanyObserver = observer;
  g2yCompanyRefreshSummary(group);
  g2yCompanyRefreshAudit(group);
}

const g2yPreviousRenderGate2 = renderGate2Redesign;
renderGate2Redesign = function (gate, cards) {
  const result = g2yPreviousRenderGate2.apply(this, arguments);
  if (gate?.id === "gate-2") g2yCompanyMount();
  else { g2yCompanyObserver?.disconnect(); g2yCompanyObserver = null; }
  return result;
};
