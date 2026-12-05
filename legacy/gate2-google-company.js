/* Gate 2 company Google workspace. The three service cards remain the data owners. */
const G2G_COMPANY_SECTIONS = Object.freeze([
  { id: "ga4", selector: '[data-g2sb-id="company-ga4"]' },
  { id: "gsc", selector: '[data-g2sb-id="company-gsc"]' },
  { id: "ads", selector: '[data-g2sb-id="company-google-ads"]' },
]);

let g2gCompanyObserver = null;
function g2gCompanySync(group) {
  for (const definition of G2G_COMPANY_SECTIONS) {
    const node = group.querySelector(definition.selector);
    if (node && node.dataset.g2yUnit !== definition.id) node.dataset.g2yUnit = definition.id;
    // The shared step editor replaces a card without going through the global
    // title decorator. Keep the visible company suffix after that replacement.
    const title = node?.querySelector(':scope > summary .g2sb-title');
    if (title && !/\s*·\s*Компания\s*$/u.test(title.textContent))
      title.textContent = `${title.textContent.trim()} · Компания`;
  }
  const statuses = G2G_COMPANY_SECTIONS.map(definition => group.querySelector(definition.selector))
    .filter(Boolean).map(g2yCompanyStatus);
  const summary = guruReadinessFromStatuses(statuses);
  const applicable = summary.total - summary.notRequired;
  const status = !applicable ? "not_needed" : summary.problem ? "problem" : summary.ready === applicable ? "ready"
    : summary.ready || summary.inProgress ? "in_progress" : "not_started";
  const badge = group.querySelector("[data-g2g-status]");
  badge.dataset.status = status;
  badge.className = `status-pill status-${status}`;
  badge.textContent = g2wStatusLabel(status);
  const progress = group.querySelector("[data-g2y-summary]");
  progress.textContent = [
    applicable ? `Готово ${summary.ready} из ${applicable} сервисов` : "",
    summary.notRequired ? `${summary.notRequired} из ${summary.total} вне расчёта` : "",
  ].filter(Boolean).join(" · ");
}
function g2gCompanyMount() {
  const scope = document.querySelector('.g2w-workspace [data-g2w-scope="company"]');
  if (!scope) {
    g2gCompanyObserver?.disconnect();
    g2gCompanyObserver = null;
    return;
  }
  if (scope.querySelector(':scope > [data-g2g-company]')) return;
  g2gCompanyObserver?.disconnect();
  g2gCompanyObserver = null;

  const units = G2G_COMPANY_SECTIONS.map(section =>
    scope.querySelector(`:scope > ${section.selector}`));
  // Do not move a partial set: all three original blocks stay visible until
  // the complete company view is available.
  if (units.some(node => !node)) return;

  const group = document.createElement("details");
  group.className = "g2y-company g2g-company";
  group.dataset.g2gCompany = "";
  group.dataset.uiKeeperKey = "g2g:company";
  group.open = true;
  group.setAttribute("aria-labelledby", "g2g-company-title");
  group.innerHTML = `<summary class="g2y-company-header">
    <div class="g2sb-heading"><h3 id="g2g-company-title">Google</h3><span data-g2g-status></span></div>
    <span data-g2y-summary aria-live="polite"></span>
  </summary>`;
  units[0].insertAdjacentElement("beforebegin", group);

  G2G_COMPANY_SECTIONS.forEach((definition, index) => {
    const section = document.createElement("section");
    section.className = "g2y-company-section";
    const node = units[index];
    node.dataset.g2yUnit = definition.id;
    section.append(node);
    group.append(section);
  });

  // The shared step editor replaces a service node when it opens or saves an
  // inline editor. Watch the provider container so its new header is included.
  const observer = new MutationObserver(mutations => {
    const affectsUnit = mutations.some(mutation =>
      mutation.target.closest?.("[data-g2sb-id]") ||
      [...mutation.addedNodes].some(node => node.nodeType === 1 &&
        (node.matches?.("[data-g2sb-id]") || node.querySelector?.("[data-g2sb-id]"))));
    if (affectsUnit) g2gCompanySync(group);
  });
  observer.observe(group, { subtree: true, attributes: true,
    attributeFilter: ["class", "data-status"], childList: true, characterData: true });
  g2gCompanyObserver = observer;
  g2gCompanySync(group);
}

const g2gPreviousRenderGate2 = renderGate2Redesign;
renderGate2Redesign = function (gate, cards) {
  const result = g2gPreviousRenderGate2.apply(this, arguments);
  if (gate?.id === "gate-2") g2gCompanyMount();
  else { g2gCompanyObserver?.disconnect(); g2gCompanyObserver = null; }
  return result;
};
