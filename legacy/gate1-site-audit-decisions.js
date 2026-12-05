/* Gate 1 company site audit: an explicit decision for each existing card.
   The decision lives beside the card's source data and never clears its fields. */
const G1_SITE_AUDIT_DECISION_IDS_V631 = new Set([
  "card-21", "card-22-hub", "card-22", "card-23", "card-24",
  "card-25", "card-26", "card-27", "card-28", "card-29",
  "card-30", "card-31", "card-32", "card-site-header-v497",
  "card-site-footer-v497", "card-35", "card-37",
  "card-legal-offer", "card-legal-returns", "card-legal-user-agreement",
]);

function g1SiteAuditDecisionCardV631(card) {
  return G1_SITE_AUDIT_DECISION_IDS_V631.has(card?.id) && !card?._merged;
}

function g1SiteAuditDecisionV631(card, workspace = state) {
  const value = card?.siteAuditDecisionV631;
  if (value === "implemented" && card.id === GATE1_LEGAL_AUDIT_CARDS.user_agreement) {
    const rule = g1LegalAuditRules(card, workspace)[0];
    if (rule?.decision === "required" && rule.placement === "page") {
      const key = guruSiteRulesConfirmationKey(rule);
      if (!key || key !== card.siteAuditAgreementKey) return "";
    }
  }
  return value === "implemented" || value === "excluded" ? value : "";
}

function g1LegalAuditRules(card, workspace = state) {
  if (!GURU_LEGAL_ROWS.some(([, , id]) => id === card.id)) return [];
  return deriveLegalPages(workspace).rows.filter(row => row.auditCardId === card.id).map(row => {
    const foreign = typeof g2LegalSelected === "function" && g2LegalSelected(workspace).some(id => id !== "ru");
    return foreign && row.id !== "user_agreement" && row.decision === "not_required"
      ? { ...row, decision: "review", label: "Сверьте местные требования" } : row;
  });
}

function g1RefreshLegalAuditReadiness(workspace) {
  guruGateViewCache.delete("gate-1");
  guruGateViewCache.delete("gate-2");
  guruGateReadinessCache.delete("gate-2");
  const cards = workspace?.gates?.find(gate => gate.id === "gate-1")?.cards || [];
  const ids = new Set([...GURU_LEGAL_ROWS.map(([, , cardId]) => cardId), GURU_SITE_FOOTER_ID_V497]);
  for (const card of cards) if (ids.has(card.id)) recalculateStatusForCard(card, workspace);
}

function g1LegalAuditSummary(rules, workspace = state) {
  if (!rules.length) return "";
  const questions = deriveLegalPages(workspace).questions;
  const agreement = rules.find(row => row.id === "user_agreement");
  const question = agreement ? questions.find(item => item.key === agreement.questionKey)
    : questions.find(item => item.blocking && !item.filled);
  return `<aside class="g1-legal-audit-rules">
    ${rules.map(row => `<p><strong>${escapeHtml(row.name)} · ${escapeHtml(row.label)}</strong>
      <span>${escapeHtml(MEGA_PLATFORM_LEGAL_HELP[row.id][0])}
        <a href="${escapeAttr(MEGA_PLATFORM_LEGAL_HELP[row.id][1])}" target="_blank" rel="noopener noreferrer">Источник</a></span></p>`).join("")}
    ${guruLegalProjectLink(question && !question.filled ? "Открыть незаполненное поле в Gate 0" : "Открыть условия проекта в Gate 0", question?.key)}
  </aside>`;
}

const g1SiteAuditPreviousRecalculateV631 = recalculateStatusForCard;
recalculateStatusForCard = function (card, workspace = state) {
  const result = g1SiteAuditPreviousRecalculateV631.apply(this, arguments);
  if (!g1SiteAuditDecisionCardV631(card) || card.id === GURU_SITE_FOOTER_ID_V497) return result;
  const decision = g1SiteAuditDecisionV631(card, workspace);
  const rules = g1LegalAuditRules(card, workspace);
  if (card.id === "card-28") {
    const assessment = guruDeliveryAudit(card, workspace, rules);
    card.status = assessment.status;
    for (const check of assessment.checks) guruReadinessValue(check.filled, check);
    return result;
  }
  const agreement = rules.find(row => row.id === "user_agreement");
  if (agreement) {
    card.status = agreement.decision !== "required" || agreement.placement !== "page" ? "not_required"
      : agreement.filled && decision === "implemented" ? "ready"
      : agreement.filled ? "in_progress" : "not_started";
    return result;
  }
  if (card.id === GATE1_LEGAL_AUDIT_CARDS.cookie_banner) return result;
  if (rules.length && card.id !== "card-27" && rules.every(row => row.decision === "not_required")) card.status = "not_required";
  else if (rules.some(row => row.decision === "unknown")) card.status = "in_progress";
  else if (decision === "implemented") card.status = "ready";
  else if (decision === "excluded" && rules.every(row => ["review", "not_required"].includes(row.decision))) card.status = "not_required";
  else if (rules.some(row => row.decision === "required") && card.status === "not_required") card.status = "in_progress";
  return result;
};

const g1SiteAuditPreviousFieldsV631 = cardUserFieldsHtml;
cardUserFieldsHtml = function (card) {
  const html = g1SiteAuditPreviousFieldsV631.apply(this, arguments);
  if (!g1SiteAuditDecisionCardV631(card)) return html;
  const decision = g1SiteAuditDecisionV631(card);
  const rules = g1LegalAuditRules(card);
  if (rules.some(row => row.id === "user_agreement" && row.placement === "offer"))
    return g1LegalAuditSummary(rules) +
      '<button type="button" class="small-btn" data-open-audit-page="card-legal-offer">Открыть правила в публичной оферте</button>';
  const lockExclusion = rules.some(row => ["required", "unknown"].includes(row.decision));
  const delivery = card.id === "card-28";
  if (card.id === GATE1_LEGAL_AUDIT_CARDS.cookie_banner) {
    const prior = decision ? `<p class="muted">Прежняя отметка · ${decision === "implemented" ? "Реализовано" : "Не учитывать"}.</p>` : "";
    return cookieV130OverviewHtml(card) + html + (cookieV130Plan(card).config ? "" : cookieV130SourcesHtml(card, prior));
  }
  const controls = `<div class="g1-site-audit-decisions-v631" data-g1-site-audit-decisions-v631="${escapeAttr(card.id)}" role="group" aria-label="Решение по блоку ${escapeAttr(card.title || "")}">
    <label><input type="checkbox" id="g1-site-audit-implemented-${escapeAttr(card.id)}" data-g1-site-audit-decision-v631="implemented" ${decision === "implemented" ? "checked" : ""}><span>Реализовано</span></label>
    <label><input type="checkbox" data-g1-site-audit-decision-v631="excluded" ${decision === "excluded" ? "checked" : ""} ${lockExclusion && decision !== "excluded" ? "disabled" : ""}><span>Не учитывать</span></label>

  </div>`;
  return `${delivery ? guruDeliveryAuditSummaryHtml(card) : ""}${g1LegalAuditSummary(rules)}${html}${controls}`;
};

const g1SiteAuditPreviousStatusLabelV631 = g1CardStatusLabel;
g1CardStatusLabel = function (card) {
  if (g1SiteAuditDecisionCardV631(card)) {
    if (card.id === GATE1_LEGAL_AUDIT_CARDS.user_agreement && card.status === "not_required")
      return g1LegalAuditRules(card)[0]?.label || "Не известно";
    if (card.status === "not_required") return "Не учитывается";
    if (card.id !== GATE1_LEGAL_AUDIT_CARDS.cookie_banner && g1LegalAuditRules(card).some(row => row.decision === "unknown")) return "Нужно уточнить";
  }
  return g1SiteAuditPreviousStatusLabelV631.apply(this, arguments);
};

function g1SiteAuditDecisionGroupV631(cards) {
  const excluded = cards.filter((card) => card.status === "not_required").length;
  const included = cards.length - excluded;
  const ready = cards.filter((card) => card.status === "ready").length;
  const touched = cards.some((card) => card.status && card.status !== "not_started");
  return {
    progress: `${ready} из ${included} блоков готово${excluded ? ` · ${excluded} не учитывается` : ""}`,
    status: !included ? "not_required" : ready === included ? "ready" :
      touched ? "in_progress" : "not_started",
  };
}

const g1SiteAuditPreviousSectionStatusV631 = getSectionStatus;
getSectionStatus = function (cards) {
  if (cards?.length && cards.every(g1SiteAuditDecisionCardV631))
    return g1SiteAuditDecisionGroupV631(cards).status;
  return g1SiteAuditPreviousSectionStatusV631.apply(this, arguments);
};

const g1SiteAuditPreviousSectionProgressV631 = getSectionProgressText;
getSectionProgressText = function (cards) {
  if (cards?.length && cards.every(g1SiteAuditDecisionCardV631))
    return g1SiteAuditDecisionGroupV631(cards).progress;
  return g1SiteAuditPreviousSectionProgressV631.apply(this, arguments);
};

function g1SiteAuditRefreshGroupV631(article) {
  const group = article?.closest?.('[data-g1-company-block-v299="site-structure-audit"]');
  if (!group) return;
  const cards = [...group.querySelectorAll(":scope > .g1-section-body > .g1-card[data-card]")]
    .map((node) => state?.gates?.find((gate) => gate.id === "gate-1")?.cards
      ?.find((card) => card.id === node.dataset.card))
    .filter(Boolean);
  const summary = g1SiteAuditDecisionGroupV631(cards);
  const header = group.querySelector(":scope > .g1-section-header");
  const badge = header?.querySelector(".status-pill");
  const progress = header?.querySelector(".g1-section-progress");
  if (badge) {
    badge.className = `status-pill status-${summary.status}`;
    badge.textContent = STATUS_LABELS[summary.status] || summary.status;
  }
  if (progress) progress.textContent = summary.progress;
}

document.addEventListener("change", (event) => {
  const input = event.target?.closest?.("[data-g1-site-audit-decision-v631]");
  if (!input || activeGateId !== "gate-1") return;
  const choice = input.dataset.g1SiteAuditDecisionV631;
  const controls = input.closest("[data-g1-site-audit-decisions-v631]");
  const cardId = controls?.dataset.g1SiteAuditDecisionsV631;
  const card = state?.gates?.find((gate) => gate.id === "gate-1")?.cards
    ?.find((item) => item.id === cardId);
  if (!g1SiteAuditDecisionCardV631(card) ||
      !["implemented", "excluded"].includes(choice)) return;
  const lockExclusion = g1LegalAuditRules(card).some(row => ["required", "unknown"].includes(row.decision));
  if (lockExclusion && choice === "excluded" && input.checked) {
    input.checked = g1SiteAuditDecisionV631(card) === "excluded";
    return;
  }
  if (input.checked) {
    card.siteAuditDecisionV631 = choice;
    if (choice === "implemented" && card.id === GATE1_LEGAL_AUDIT_CARDS.user_agreement)
      card.siteAuditAgreementKey = guruSiteRulesConfirmationKey(g1LegalAuditRules(card)[0]);
  }
  else delete card.siteAuditDecisionV631;
  const decision = g1SiteAuditDecisionV631(card);
  controls.querySelectorAll("[data-g1-site-audit-decision-v631]").forEach((item) => {
    item.checked = item.dataset.g1SiteAuditDecisionV631 === decision;
    if (item.dataset.g1SiteAuditDecisionV631 === "excluded") item.disabled = lockExclusion && !item.checked;
  });
  recalculateStatusForCard(card, state);
  const article = controls.closest(".g1-card[data-card]");
  if (article) g1PointUpdateBadge(card, { nav: false });
  g1SiteAuditRefreshGroupV631(article);
  if (card.id !== GURU_SITE_FOOTER_ID_V497 && document.querySelector(".guru-footer-guide-v499"))
    guruSiteChromeQueueRefreshV499();
  flashSaving({ skipProductSelectorRefresh: true });
}, true);

/* Page header status ("Готово" / "В работе" next to «Нужна») is rendered once per
   Gate 1 render. Field edits (manual or AI «Применить») already refresh the card
   badge through g1PointUpdateBadge; refresh the page header pill there too, with
   the same pageStructureStatus rule. Display only: no data is written. */
const g1PagePillPreviousBadgeV632 = g1PointUpdateBadge;
g1PointUpdateBadge = function (card) {
  const result = g1PagePillPreviousBadgeV632.apply(this, arguments);
  g1PagePillRefreshV632(card);
  if (card?.id === GURU_SITE_FOOTER_ID_V497) {
    guruFooterRefreshChecksV499(card);
  } else if (guruIsCatalogPageCardV496(card) && document.querySelector(".guru-footer-guide-v499")) {
    guruSiteChromeQueueRefreshV499();
  }
  if (card?.id === "card-28") {
    guruDeliveryRefreshAuditUi(card);
    g1SiteAuditRefreshGroupV631(document.querySelector('article[data-card="card-28"]'));
  }
  if (card?.id === GATE1_LEGAL_AUDIT_CARDS.cookie_banner) {
    guruGateViewCache.delete("gate-2");
    guruGateReadinessCache.delete("gate-2");
    const article = document.querySelector('article[data-card="card-35"]');
    const overview = article?.querySelector("[data-cookie-overview]");
    if (overview) {
      const html = cookieV130OverviewHtml(card);
      const template = document.createElement("template");
      template.innerHTML = html;
      const next = template.content.firstElementChild.innerHTML;
      if (overview.innerHTML !== next) overview.innerHTML = next;
    }
    g1SiteAuditRefreshGroupV631(article);
  }
  return result;
};

function g1PagePillRefreshV632(card) {
  if (!card?.id || !Array.isArray(card.pageRows) || !card.pageRows.length) return;
  const heads = document.querySelectorAll(`[data-card="${CSS.escape(card.id)}"] .route-card-head`);
  for (const head of heads) {
    const pill = head.querySelector(":scope > .status-pill");
    const index = Number(head.querySelector("[data-gate1-page-index]")?.dataset.gate1PageIndex ?? 0);
    const row = card.pageRows[Number.isInteger(index) ? index : 0];
    // «Не требуется» / «Под вопросом» are fixed labels of the page need selector.
    const privacyRequired = guruLegalPrivacyAuditRequired(card);
    const unified = privacyRequired || card.id === "card-28";
    if (!pill || !row || (!unified && ["not_needed", "undecided"].includes(row.pageNeeded))) continue;
    const status = unified ? card.status : pageStructureStatus(row);
    pill.className = `status-pill status-${status}`;
    pill.textContent = unified ? g1CardStatusLabel(card) : STATUS_LABELS[status] || status;
  }
}
