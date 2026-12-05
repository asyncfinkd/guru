/* Shared, view-only editor primitives for every Gate 1 site page block.
   The page renderers and their existing input handlers remain the data source. */
const GURU_SITE_EDITOR_COLLECTIONS_V543 = [
  ".guru-hub-preview-grid-v504",
  ".guru-category-review-grid-v511",
  ".goat-product-delivery-cards-v515",
  ".goat-product-reviews-grid-v514",
  ".guru-home-case-grid-v509",
  ".guru-home-facts-grid-v509",
  ".guru-home-generic-content-v509",
].join(",");

function guruSiteEditorCaptionV543(caption) {
  if (!caption || caption.dataset.guruSiteCaptionV542) return;
  caption.dataset.guruSiteCaptionV542 = "1";
  caption.classList.add("guru-site-field-caption-v542");
  const text = caption.textContent.trim();
  const split = text.indexOf(" · ");
  if (split < 0 || caption.children.length) return;
  const title = document.createElement("strong");
  const detail = document.createElement("small");
  title.textContent = text.slice(0, split);
  detail.textContent = text.slice(split + 3);
  caption.replaceChildren(title, detail);
}

function guruSiteEditorCtaV543(holder, control) {
  holder.classList.add("guru-site-editor-cta-v543");
  if (!control) return;
  const secondary = holder.matches(".guru-category-lead-call-v510, .goat-product-live-button-v515.is-outline") ||
    control.dataset.pageContextKey === "secondaryButton" ||
    control.dataset.pageContextKey === "catalogLeadMagnetCallButtonV510" ||
    control.dataset.buttonIndex === "1";
  holder.classList.toggle("is-secondary", secondary);
  holder.classList.toggle("is-primary", !secondary);
  holder.style.setProperty("--guru-site-cta-width-v543",
    `${Math.max(14, Math.min(42, [...String(control.value || "")].length + 2))}ch`);
}

function guruDecorateSiteBlockEditorsV542(root = els.contentArea) {
  if (!root || activeGateId !== "gate-1") return;
  root.querySelectorAll(
    ".g1-redesign .page-structure-card",
  ).forEach((page) => {
    page.classList.add("guru-site-page-editor-v542");
    page.querySelectorAll("details[data-v22-site-section]").forEach((block) => {
      block.classList.add("guru-site-block-editor-v542");
      block.querySelectorAll(
        ".guru-hub-inline-editor-v507, .goat-product-page-frame-v515, .v22-site-canvas, .route-section-grid",
      ).forEach((canvas) => canvas.classList.add("guru-site-editor-canvas-v543"));
      if (!block.querySelector(".guru-site-editor-canvas-v543"))
        block.querySelector(":scope > .v22-section-body")
          ?.classList.add("guru-site-editor-canvas-v543");
      block.querySelectorAll(GURU_SITE_EDITOR_COLLECTIONS_V543).forEach((collection) => {
        collection.classList.add("guru-site-editor-collection-v543");
        [...collection.children].forEach((item) =>
          item.classList.add("guru-site-editor-item-v543"));
      });
      block.querySelectorAll("label").forEach((label) => {
        const control = [...label.children].find((child) =>
          child.matches?.('input:not([type="file"]):not([type="checkbox"]):not([type="radio"]), textarea, select'));
        if (!control) return;
        label.classList.add("guru-site-editor-field-v543");
        const caption = [...label.children].find((child) => child.matches?.("span, small"));
        const isCta = label.classList.contains("guru-hub-inline-button-v507") ||
          label.classList.contains("guru-home-segment-cta-v541") ||
          label.closest(".goat-product-button-preview-v514.is-primary");
        if (isCta) {
          if (caption && caption.textContent.trim() !== "CTA") {
            caption.title = caption.textContent.trim();
            caption.textContent = "CTA";
          }
          guruSiteEditorCtaV543(label, control);
        }
        guruSiteEditorCaptionV543(caption);
        if (!control.value && !control.getAttribute("placeholder") &&
            /заголовок/i.test(caption?.textContent || "") &&
            control.matches("input, textarea"))
          control.placeholder = "Заголовок не заполнен";
      });
      block.querySelectorAll(".goat-product-live-button-v515").forEach((button) =>
        guruSiteEditorCtaV543(button, button.querySelector("input")));
    });
  });
}

const __guruSitePrevRenderAccordionV542 = renderGate1Accordion;
renderGate1Accordion = function () {
  const result = __guruSitePrevRenderAccordionV542.apply(this, arguments);
  guruDecorateSiteBlockEditorsV542();
  return result;
};

const __guruSitePrevMountBodyV542 = gate1MountAccordionBodyV302;
gate1MountAccordionBodyV302 = function () {
  const body = __guruSitePrevMountBodyV542.apply(this, arguments);
  if (body) guruDecorateSiteBlockEditorsV542(els.contentArea);
  return body;
};

let guruSiteBlockDecorateFrameV542 = null;
const guruSiteBlockObserverV542 = new MutationObserver((mutations) => {
  if (activeGateId !== "gate-1" || guruSiteBlockDecorateFrameV542 !== null) return;
  const changedPage = mutations.some((mutation) => [...mutation.addedNodes].some((node) =>
    node.nodeType === 1 && (node.closest?.(".page-structure-card") ||
      node.matches?.(".page-structure-card") || node.querySelector?.(".page-structure-card"))));
  if (!changedPage) return;
  guruSiteBlockDecorateFrameV542 = requestAnimationFrame(() => {
    guruSiteBlockDecorateFrameV542 = null;
    guruDecorateSiteBlockEditorsV542(els.contentArea);
  });
});
guruSiteBlockObserverV542.observe(els.contentArea, { childList: true, subtree: true });

document.addEventListener("input", (event) => {
  const holder = event.target?.closest?.(".guru-site-editor-cta-v543");
  if (holder) guruSiteEditorCtaV543(holder, event.target);
});

/* Delivery is an existing Gate 1 page, using the shared inline page editor.
   No migration: existing fields, IDs, audit state and Platform URLs stay owned
   by their original records. Legal guidance is separate from company terms. */
function guruDeliverySectionsV1() {
  const field=(key,label,hint)=>ctxField(key,label,hint,'textarea');
  const section=(key,title,task,fields)=>({key,title,task,fields,
    standard:'Tilda: '+(key==='delivery_hero_v1'?'CR01':'TX01')+' — Все применимые поля заполнены подтверждёнными условиями. Это готовность содержания, не юридическое заключение.'});
  return [
    section('delivery_hero_v1','1. Герой','Объяснить способы получения заказа и условия покупки.',[
      rowField('h1','H1 страницы','Название страницы'),field('deliveryIntroV1','Краткое описание','Получение заказа и условия покупки без выдуманных обещаний')]),
    section('delivery_service','2. Доставка','До заказа объяснить, куда, как, когда и на каких условиях передаётся заказ.',[
      field('deliveryGeographyV1','География','Подтверждённые регионы доставки'),
      field('deliveryFormats','Способы получения','Существующие способы доставки или самовывоза'),
      field('deliveryTiming','Сроки','Утверждённые сроки и момент их отсчёта'),
      field('deliveryCostV1','Стоимость','Стоимость или прозрачный порядок расчёта до заказа'),
      field('deliveryReceiptV1','Получение заказа','Уведомление, передача и проверка заказа')]),
    section('delivery_payment_v1','3. Оплата','Объяснить оплату и подтверждение заказа.',[
      field('deliveryPayment','Способы оплаты','Фактически доступные способы'),
      field('deliveryPaymentMomentV1','Момент оплаты','Подтверждённый порядок предоплаты или оплаты при получении'),
      field('deliveryConfirmationV1','Подтверждение','Как подтверждаются заказ и оплата')]),
    section('delivery_returns_v1','4. Возврат и обмен','Разделить отказ до получения, качественный товар и товар с недостатками.',[
      field('deliveryCancellationV1','Отмена заказа','Отказ до передачи заказа'),
      field('deliveryReturnGoodV1','Возврат качественного товара','Дистанционная продажа; индивидуальные свойства не равны любой ручной работе'),
      field('deliveryReturnDefectV1','Товар с недостатками','Права по статье 18; не смешивать с возвратом качественного товара'),
      field('deliveryReturnProcedureV1','Сроки и обращение','Законные сроки и фактический порядок обращения'),
      field('deliveryReturnTransferV1','Передача возвращаемого товара','Удобный дистанционный способ с возможностью проверки продавцом')]),
    section('delivery_guarantees_v1','5. Гарантии','Объяснить применимые гарантии, сохраняя законные права.',[
      field('deliveryGuarantees','Применимые гарантии','Только установленные гарантии, без выдуманного срока'),
      field('deliveryDefectReviewV1','Рассмотрение недостатков','Проверка качества и экспертиза в предусмотренных законом случаях'),
      field('deliveryBuyerRightsV1','Права покупателя','Права по статьям 18 и 19 не ограничиваются коммерческой гарантией'),
      field('deliveryClaimsV1','Предъявление требований','Как направить требование и получить ответ')]),
    section('delivery_contacts_v1','6. Контакты и обращения','Помочь обратиться к продавцу; контакты и документы берутся из существующих источников.',[
      field('deliveryContactIntroV1','Обращение к продавцу','Способ подачи претензии и ссылка на сведения о продавце')])
  ];
}

function guruDeliveryContentV1(row, workspace = state, legal = deriveLegalPages(workspace)) {
  const rules = new Map(legal.rows.map(rule => [rule.id, rule]));
  const goods = legal.questions.find(question => question.key === "legalSaleTypeV1")?.value;
  return guruDeliverySectionsV1().map(section => {
    const rule = { delivery_service: rules.get("delivery"), delivery_payment_v1: rules.get("payment"),
      delivery_returns_v1: rules.get("returns") }[section.key];
    const active = row?.contextFields?.[section.key + "__mode"] !== "not_needed" &&
      rule?.decision !== "not_required" && rule?.mode !== "services" &&
      !(section.key === "delivery_guarantees_v1" && goods === "services");
    const fields = guruRequiredFields(section.fields).map(field => ({ label: field.label,
      selector: field.kind === "row" ? `[data-gate1-page-field="${field.field}"]` : `[data-page-context-key="${field.key}"]`,
      filled: v22IsFilled(field.kind === "row" ? row?.[field.field] : row?.contextFields?.[field.key]) }));
    const filled = fields.filter(field => field.filled).length;
    return { ...section, active, fields, status: !active ? "not_required" : filled === fields.length ? "ready"
      : filled > 0 ? "in_progress" : "not_started" };
  });
}

function guruDeliveryAudit(card, workspace = state, rules = g1LegalAuditRules(card, workspace)) {
  const legal = deriveLegalPages(workspace);
  const row = card?.pageRows?.[0];
  const sections = guruDeliveryContentV1(row, workspace, legal).filter(section => section.active);
  const done = sections.filter(section => section.status === "ready").length;
  const question = legal.questions.find(entry => !entry.filled);
  const progress = `Заполнено разделов: ${done} из ${sections.length}.`;
  const result = (status, message, checks = [], target = null) => ({ status, message, progress, checks, target });
  const gate0 = (itemId, field) => ({ key: "F", gateId: "gate-0", cardId: "card-7", itemId, field });
  if (rules.length && rules.every(rule => rule.decision === "not_required"))
    return result("not_required", "По условиям проекта доставка и сведения об оплате в этом блоке не требуются.",
      [], gate0("legalAudienceV1", "legal-answer"));
  if (rules.some(rule => rule.decision === "unknown"))
    return result("in_progress", "Уточните условия проекта, чтобы определить применимость доставки и оплаты.",
      [], gate0(question?.key || "legalAudienceV1", "legal-answer"));
  const decision = g1SiteAuditDecisionV631(card);
  if (decision === "excluded" && rules.every(rule => rule.decision === "review" || rule.decision === "not_required"))
    return result("not_required", "Блок исключён вручную по результатам аудита.");
  if (decision === "implemented")
    return result("ready", "Готово по отметке «Реализовано».", []);
  if (!row) return result("not_started", "Добавьте содержимое страницы.");
  const checks = sections.flatMap(section => section.fields);
  checks.push({ selector: '[data-gate1-page-field="title"]', label: "SEO · Title", filled: v22IsFilled(row.title) },
    { selector: '[data-gate1-page-field="description"]', label: "SEO · Description", filled: v22IsFilled(row.description) });
  const address = rules.find(rule => rule.decision !== "not_required" && !guruSiteChromeValidUrlV497(rule.url));
  const technical = cwvBlockStatus(row);
  if (technical === "problem" || technical === "needs_attention")
    return result(technical, "Проверьте технические показатели страницы.", [
      { selector: '[data-cwv-card="card-28"][data-cwv-field="performance"]', label: "Проверьте технические показатели", filled: false },
    ]);
  if (address) return result(checks.some(field => field.filled) ? "in_progress" : "not_started",
    `Укажите в Платформе адрес для «${address.name}».`, [], gate0(address.id, "url"));
  const next = checks.find(field => !field.filled);
  if (next) return result(checks.some(field => field.filled) ? "in_progress" : "not_started",
    `Заполните «${next.label}».`, checks);
  return result("ready", "Адреса и применимые поля модели заполнены. Публикацию и юридическую проверку можно подтвердить отдельно.");
}

function guruDeliveryAuditSummaryHtml(card, assessment = guruDeliveryAudit(card)) {
  const target = assessment.target;
  const link = target ? g2SourceLinkHtmlV267(target, target.field === "url" ? "Открыть поле URL в Gate 0" : "Открыть условия проекта в Gate 0", card.id) : "";
  return `<div class="g1-legal-audit-rules" data-delivery-audit-summary><strong>Как считается статус</strong>
    <p><span>${escapeHtml(assessment.progress)} ${escapeHtml(assessment.message)}</span></p>${link}
    ${assessment.status === "in_progress" && !target ? '<a href="#g1-site-audit-implemented-card-28">Подтвердить результат проверки сайта</a>' : ""}</div>`;
}

function guruDeliveryRefreshAuditUi(card) {
  const article = document.querySelector('article[data-card="card-28"]');
  if (!article) return;
  const summary = article.querySelector("[data-delivery-audit-summary]");
  if (summary) {
    const template = document.createElement("template");
    template.innerHTML = guruDeliveryAuditSummaryHtml(card);
    const next = template.content.firstElementChild;
    if (summary.innerHTML !== next.innerHTML) summary.replaceWith(next);
  }
  const row = card.pageRows?.[0];
  for (const section of guruDeliveryContentV1(row)) {
    const badge = article.querySelector(`[data-delivery-content-status="${section.key}"]`);
    if (!badge) continue;
    badge.className = `status-pill status-${section.status}`;
    badge.textContent = STATUS_LABELS[section.status] || section.status;
  }
}

function guruDeliveryContextV1(workspace=state) {
  const cards=workspace?.gates?.find(g=>g.id==='gate-1')?.cards||[],project=workspace?.project||{};
  const sources=[],omitted=[],seen=new Set();let remaining=160000;
  const forbidden=/password|secret|token|credential|authorization|api.?key|private.?key|cookie|session|bank.?account|card.?number/i;
  const add=(source,value,label=source)=>{
    if(typeof value!=='string'&&typeof value!=='number')return;
    const text=String(value).trim();if(!text||seen.has(source)||forbidden.test(source))return;seen.add(source);
    if(text.length>remaining){omitted.push({source,characters:text.length,reason:'Объём контекста превышен; источник не проверен целиком.'});return;}
    remaining-=text.length;sources.push({source,label,value:text});
  };
  const visit=(value,path,depth=0)=>{
    if(depth>6||forbidden.test(path))return;
    if(typeof value==='string'||typeof value==='number'){add(path,value);return;}
    if(Array.isArray(value)){value.forEach((v,i)=>{if(!v?.archived_at)visit(v,path+'['+i+']',depth+1)});return;}
    if(value&&typeof value==='object'&&!value.archived_at)for(const [key,v]of Object.entries(value))
      if(!/^(?:id|status|mode|flag|createdAt|updatedAt|archived_at|proof|result|checkedAt)$/i.test(key))visit(v,path+'.'+key,depth+1);
  };
  for(const f of guruPassportCompanyFacts(workspace))add('passport.'+f.key,f.value,f.label);
  for(const key of ['seller','sellerDetails','legalEntity','legalEntities','requisites','companyDetails','company','contacts','legalName','legalAddress','inn','ogrn','ogrnip','phone','email','address','delivery','deliveryTerms','payment','paymentTerms','returns','guarantees'])visit(project[key],'project.'+key);
  for(const card of cards.filter(c=>['card-27','card-29'].includes(c.id)))
    for(const row of card.pageRows||[])visit(row.contextFields,'gate-1.'+card.id+':'+row.id);
  for(const card of workspace?.gates?.find(g=>g.id==='gate-0')?.cards||[])
    if(card.fields)for(const [key,value]of Object.entries(card.fields))if(/юр|реквиз|продав|компани|адрес|почт|телефон|достав|оплат|возврат|гарант|seller|legal|compan|contact|address|phone|email|delivery|payment|return|guarantee|^(?:inn|ogrn|ogrnip)$/i.test(key))visit(value,'gate-0.'+card.id+'.fields.'+key);
  for(const row of cards.find(c=>c.id==='card-24')?.pageRows||[])
    for(const key of ['productDeliveryGuaranteeV253','productHeroShortDescriptionV254'])visit(row.contextFields?.[key],'gate-1.card-24:'+row.id+':'+key);
  const platform=workspace?.gates?.find(g=>g.id==='gate-0')?.cards?.find(isMegaMarketingCard)?.megaMarketing?.platformV2;
  for(const item of platform?.legal||[])if(item.comment)add('Platform.legal:'+item.name,item.comment);
  const products=(project.catalogItemsV189||[]).filter(p=>p&&!p.archived_at).map(p=>({id:p.id,name:p.name,type:p.type,continuum:p.continuum,description:p.description}));
  for(const product of products)visit({name:product.name,type:product.type,continuum:product.continuum,description:product.description},'catalog:'+product.id);
  const documents=['company_details','offer','returns','privacy'].map(key=>({key,url:megaPlatformUrl('fixed',key,workspace)})).filter(d=>d.url);
  const components=guruDeliverySectionsV1().map(s=>({key:s.key,title:s.title,codes:guruTildaSavedCodesV528(guruTildaKeyV528('card-28',s.key),workspace)||[s.key==='delivery_hero_v1'?'CR01':'TX01'],fields:s.fields.map(f=>f.key||f.field)}));
  return {sources,products,documents,components,omitted};
}

function guruDeliveryReferencesV2(section) {
  const law={name:'Закон РФ № 2300-1',url:'https://pravo.gov.ru/proxy/ips/?docbody=&nd=102014512'},rules={name:'Правила продажи № 657',url:'https://publication.pravo.gov.ru/document/0001202606010077'},ks={name:'КС РФ от 17.02.2026 № 7-П',url:'https://www.ksrf.ru/doc/KSRFDecision889199.pdf'};
  const refs={delivery_service:[[law,'ст. 10, 26.1'],[rules,'дистанционная продажа']],delivery_payment_v1:[[law,'ст. 10, 16.1'],[rules,'заказ и оплата']],delivery_returns_v1:[[law,'ст. 18, 22, 26.1'],[ks,'способ дистанционного возврата']],delivery_guarantees_v1:[[law,'ст. 18–22']],delivery_contacts_v1:[[law,'ст. 9, 10, 26.1'],[rules,'сведения о продавце и обращение']]}[section]||[];
  return refs.length?'<aside class="muted" data-delivery-references-v2>Правовые основания: '+refs.map(([ref,detail])=>'<a href="'+escapeAttr(ref.url)+'" target="_blank" rel="noopener noreferrer">'+escapeHtml(ref.name+' · '+detail)+' ↗</a>').join(' · ')+'</aside>':'';
}

/* Legal documents use the same inline fields, sections and save handlers as delivery. */
const GATE1_LEGAL_EDITOR = Object.freeze({
  company_details: { label: "Контакты и реквизиты", urlKey: "contacts", existingTemplate: true },
  privacy: { label: GURU_LEGAL_CARD_TITLES["card-29"], urlKey: "privacy", existingTemplate: true },
  data_consent: { label: GURU_LEGAL_CARD_TITLES["card-37"], urlKey: "data_consent", supplement: "Проверка согласия в формах" },
  offer: { label: "Публичная оферта", urlKey: "offer", newCard: true },
  user_agreement: { label: GURU_LEGAL_CARD_TITLES["card-legal-user-agreement"], urlKey: "user_agreement", newCard: true },
  returns: { label: "Условия возврата", urlKey: "returns", newCard: true },
  cookie_banner: { label: GURU_LEGAL_CARD_TITLES["card-35"], supplement: "Проверка баннера на сайте" },
  footer: { label: "Футер" },
});

function guruGate1LegalKind(cardId) {
  return Object.keys(GATE1_LEGAL_EDITOR).find(key => GATE1_LEGAL_AUDIT_CARDS[key] === cardId) || "";
}

const previousGate1LegalStructure = ensureGate1Structure;
ensureGate1Structure = function (workspace = state) {
  previousGate1LegalStructure(workspace);
  guruEnsureSiteChromeV497(workspace);
  const cards = workspace?.gates?.find(gate => gate.id === "gate-1")?.cards;
  const deliveryIndex = cards?.findIndex(card => card.id === "card-28") ?? -1;
  if (deliveryIndex < 0) return;
  let insertAt = deliveryIndex + 1;
  for (const [kind, editor] of Object.entries(GATE1_LEGAL_EDITOR)) {
    const id = GATE1_LEGAL_AUDIT_CARDS[kind];
    let card = cards.find(entry => entry.id === id);
    if (!card && editor.newCard) {
      card = { id, title: editor.label, gateId: "gate-1", sourceRow: id, status: "not_started",
        instruction: "Подготовьте документ по подтверждённым условиям компании и сверьте его с опубликованной страницей.",
        evidence: "", pages: "", notes: "", fields: {} };
      cards.splice(insertAt++, 0, card);
    }
    if (!card || editor.existingTemplate || card.pageRows?.length) continue;
    const row = { ...createPageStructureRow(editor.label, true), id: id + ":page", contextFields: {} };
    card.pageRows = [row];
  }
};

const previousGate1LegalMode = getGate1CardMode;
getGate1CardMode = function (card) {
  if (GATE1_LEGAL_EDITOR[guruGate1LegalKind(card?.id)]?.newCard)
    return "page_structure";
  return previousGate1LegalMode.apply(this, arguments);
};

const GATE1_LEGAL_CONTENT = Object.freeze({
  data_consent: [
    ["scope", "Объём согласия", "Сверьте цели и состав данных с формами и политикой.",
      [["scope", "Цели и данные", "Подтверждённые цели, категории данных и операции"]]],
    ["withdrawal", "Срок и отзыв", "Укажите подтверждённые сроки и рабочий способ обращения.",
      [["withdrawal", "Срок и отзыв согласия", "Срок, контакт и порядок отзыва"]]],
  ],
  offer: [
    ["seller", "Стороны и предмет", "Сверьте описание продавца, товаров или услуг и применимость документа.",
      [["seller", "Сведения о продавце и предмете", "Реквизиты из «Контакты», предмет договора"]]],
    ["order", "Заказ и оплата", "Опишите фактический порядок оформления заказа, цены и оплаты.",
      [["order", "Условия заказа и оплаты", "Порядок принятия оферты, цены и действующие способы оплаты"]]],
    ["delivery", "Исполнение, возврат и обращения", "Согласуйте с условиями доставки, гарантии и возврата.",
      [["delivery", "Исполнение и обращения", "Сроки, передача заказа, возврат и контакты"]]],
  ],
  user_agreement: [
    ["access", "Доступ и использование сайта", "Опишите функции, правила доступа и способ ознакомления с условиями.",
      [["access", "Правила доступа", "Назначение сервиса, вход и действия, доступные пользователю"]]],
    ["roles", "Права сторон и материалы", "Учитывайте фактическую роль владельца, пользователей и третьих лиц.",
      [["roles", "Права, обязанности и материалы", "Роли сторон, правила публикации материалов и модерации, если применимо"]]],
    ["requests", "Обращения и изменение правил", "Укажите реальные каналы, порядок рассмотрения обращений и условия изменения правил.",
      [["requests", "Обращения и изменения", "Канал и порядок обращений, срок при наличии основания, порядок изменения правил"]]],
  ],
  returns: [
    ["conditions", "Условия возврата", "Разделите отказ до передачи, возврат товара и претензию о недостатках.",
      [["conditions", "Сроки и применимость", "Утверждённые условия для фактических товаров и услуг"]]],
    ["process", "Порядок обращения и возврата денег", "Сверьте шаги, способы передачи и порядок расчётов.",
      [["process", "Подача обращения и расчёты", "Рабочий контакт, процедура и сроки"]]],
  ],
  cookie_banner: [
    ["actions", "Действия посетителя", "Подписи должны соответствовать действиям настроенного баннера.",
      [["accept", "Кнопка принятия", "Подпись для фактического действия"],
       ["reject", "Кнопка отказа", "Заполните, если отказ предусмотрен настройкой"],
       ["settings", "Управление выбором", "Заполните, если можно менять настройки"],
       ["policy", "Подпись ссылки на политику", "Ссылка ведёт на документ из Платформы"]]],
  ],
});

function guruGate1LegalSections(card, template) {
  const kind = guruGate1LegalKind(card.id);
  const field = (key, label, hint) => ctxField("legal_" + kind + "_" + key, label, hint, "textarea");
  const component = !GATE1_LEGAL_EDITOR[kind].urlKey;
  const hero = {
    key: "legal_" + kind + "_hero", title: "1. Первый экран", hero: true, component,
    task: "Кратко объяснить назначение для посетителя.",
    fields: kind === "footer"
      ? [field("intro", "Краткий текст о компании", "Текст для посетителя сайта")]
      : component
      ? [field("heading", "Заголовок", "Краткий заголовок компонента"),
        field("intro", kind === "cookie_banner" ? "Текст уведомления" : "Вводный текст", "Понятный текст по действующим настройкам")]
      : [rowField("h1", "H1 страницы", "Название документа"),
        field("intro", "Краткое описание", "К кому и к чему относится документ")],
  };
  const original = GATE1_LEGAL_EDITOR[kind].existingTemplate ? template.sections.map((section, index) =>
    ({ ...section, title: String(index + 2) + ". " + section.title.replace(/^\d+\.\s*/, "") })) : [];
  const shared = kind === "offer" && deriveLegalPages(state).rows.find(row => row.id === "user_agreement")?.placement === "offer";
  const contents = GATE1_LEGAL_CONTENT[kind] || [];
  const sections = (shared ? [...contents, ["site_rules", "Правила использования сайта",
    "Включите только применимые правила доступа, права сторон, правила публикации и порядок обращений.",
    [["site_rules", "Правила использования сайта", "Функции сайта, права сторон, материалы и обращения"]]]] : contents)
    .map(([key, title, task, fields], index) => ({
    key: "legal_" + kind + "_" + key, title: String(index + 2) + ". " + title, task, component,
    fields: fields.map(args => field(...args)),
  }));
  return [hero, ...original, ...sections].map(section => ({
    standard: "Тексты сверены с источниками компании и действующими настройками страницы.", ...section,
  }));
}

function guruGate1LegalSourcesHtml(kind) {
  const linked = ["company_details", "privacy", "data_consent", "offer", "returns", "user_agreement"].filter(key => key !== kind);
  return '<details class="guru-hub-inline-compact-v507"><summary>Связанные источники</summary><p>' +
    linked.map(key => '<button type="button" class="small-btn" data-open-audit-page="' + escapeAttr(GATE1_LEGAL_AUDIT_CARDS[key]) +
      '">' + escapeHtml(GATE1_LEGAL_EDITOR[key].label) + '</button>').join(' ') +
    ' <button type="button" class="small-btn" data-open-audit-page="card-28">Доставка / гарантии</button></p></details>';
}

function guruCookieBannerDraftMode(card) {
  return cookieV130Plan(card).mode;
}

function guruCookieBannerActiveFields(card, section) {
  const { mode, needsPolicyLink } = cookieV130Plan(card);
  if (mode === "none") return [];
  const enabled = Object.hasOwn(COOKIE_V130_ACTIONS, mode) ? COOKIE_V130_ACTIONS[mode] : [];
  return section.fields.filter(field => {
    const type = field.key.replace("legal_cookie_banner_", "");
    return type === "policy" ? needsPolicyLink : enabled.includes(type);
  });
}

function guruCookieT972Editor(card, row, plan) {
  const { config } = plan;
  const [intro, actions] = v22TemplateForCard(card).sections;
  const inline = (key, label, value, rows) => guruHubInlineFieldV507(card, 0, "legal_cookie_banner_" + key,
    value, label, "", { multiline: Boolean(rows), rows });
  const widgetField = ([key, label, , rows]) => inline(key, label, config.text[key], rows);
  const policyLabel = config.policy || plan.documents[0]?.name || "";
  const links = plan.documents.map((doc, index) => ({ ...doc, label: index === 0 ? policyLabel : doc.name }));
  const notes = [intro, actions].map(section => {
    const name = section === intro ? "Виджет" : "Кнопки и ссылка";
    const entries = [["result", "Указание"], ["proof", "Источник"]].map(([suffix, label]) => {
      const key = section.key + "__" + suffix;
      return row.contextFields?.[key] ? guruHubInlineFieldV507(card, 0, key, row.contextFields[key],
        name + " · " + label, "", { multiline: suffix === "result", rows: 2 }) : "";
    }).join("");
    const key = section.key + "__mode";
    const excluded = v22SectionMode(row, section) === "not_needed";
    return entries || excluded ? entries + `<label class="g1-field"><span>${name} · учитывать при генерации ИИ</span>
      <select class="g1-input" data-page-context-card-id="${escapeAttr(card.id)}" data-page-context-index="0" data-page-context-key="${key}">
        <option value="needed">Да</option><option value="not_needed" ${excluded ? "selected" : ""}>Нет</option>
      </select></label>` : "";
  }).join("");
  return `<section class="guru-cookie-editor guru-t972-editor" data-legal-page-model="cookie_banner">
    <section class="guru-t972-step" data-t972-step="widget">
      <h3>1. Виджет</h3>
      <div><a class="small-btn" href="https://tilda.ru/projects/" target="_blank" rel="noopener noreferrer">Открыть проекты Tilda ↗</a></div>
      <p>В Tilda откройте редактор страницы общей шапки или подвала. Нажмите «Добавить блок» → «Другое» → T972. Откройте «Контент» и перенесите значения ниже.</p>
      <div data-v22-site-section="${escapeAttr(intro.key)}">${COOKIE_T972_WIDGET_FIELDS.slice(0, 2).map(widgetField).join("")}</div>
      <div data-v22-site-section="${escapeAttr(actions.key)}">${COOKIE_T972_WIDGET_FIELDS.slice(2, 5).map(widgetField).join("")}</div>
      ${COOKIE_T972_WIDGET_FIELDS.slice(5).map(widgetField).join("")}
    </section>
    <section class="guru-t972-step" data-t972-step="categories">
      <h3>2. Категории cookie</h3>
      <p>В «Контенте» блока перенесите названия и описания категорий, которые используются на сайте. Обязательные cookie включены всегда. Сверьте необязательные категории с подключениями и кодом сайта.</p>
      ${config.categories.map(category => `<fieldset class="guru-cookie-extra" data-t972-category="${category.id}">
        <legend>${category.label}</legend>
        ${category.id === "essential" ? '<p class="muted">Включены всегда</p>' : `<label class="g1-field">
          <span>Использование на сайте</span><select class="g1-input" id="cookie-audit-${category.id === "analytics" ? "categories" : category.id}"
            data-cookie-category="${category.id}">
            <option value="">Автоматически · ${category.known ? "есть интеграция в GURU" : "нет сведений"}</option>
            <option value="yes" ${category.choice === "yes" ? "selected" : ""}>Используются</option>
            <option value="no" ${category.choice === "no" ? "selected" : ""}>Не используются</option>
          </select></label>`}
        ${inline(category.id + "Title", "Заголовок категории", category.title)}
        ${inline(category.id + "Description", "Описание категории", category.description, 2)}
        ${!category.enabled ? '<p class="muted">Категория пока не включена в макет.</p>' : ""}
      </fieldset>`).join("")}
    </section>
    <section class="guru-t972-step" data-t972-step="documents">
      <h3>3. Ссылки на документы</h3>
      <p>В «Контенте» выделите подпись ссылки в тексте виджета и вставьте адрес через кнопку ссылки, если редактор поля её показывает. Для подвала откройте «Контент» блока со ссылками, внесите подпись и адрес каждого документа и сохраните.</p>
      ${links.length ? `<dl class="guru-cookie-sources">${links.map(doc => `<div><dt>${escapeHtml(doc.name)}</dt>
        <dd><a href="${escapeAttr(doc.url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(doc.url)}</a></dd></div>`).join("")}</dl>
        <div data-v22-site-section="${escapeAttr(actions.key)}">${inline("policy", "Подпись первой ссылки", policyLabel)}</div>`
        : cookieV130Gate0UrlLink("privacy", "Указать URL политики в Gate 0")}
      ${links.length && !links.some(doc => doc.name === "Политика cookie") ? '<p class="muted">Отдельная политика cookie появится здесь, если добавить её в список страниц проекта в Gate 0.</p>' : ""}
    </section>
    <section class="guru-t972-step" data-t972-step="preferences">
      <h3>4. Повторное открытие настроек</h3>
      <p>Откройте «Настройки» блока T972. Установите значение ниже и сохраните настройки блока. Для ссылки в общем подвале откройте «Контент» блока со ссылками и укажите подпись и адрес.</p>
      <label class="g1-field"><span>Всегда показывать виджет для доступа посетителей к настройкам куки</span>
        <select id="cookie-audit-widget-always" data-cookie-widget-always class="g1-input">
          <option value="yes">Включено</option><option value="no" ${config.widgetAlways ? "" : "selected"}>Выключено · оставить ссылку в подвале</option>
        </select>
      </label>
      ${widgetField(COOKIE_T972_REOPEN_FIELD)}
      <label class="g1-field"><span>Адрес ссылки</span><input class="g1-input" readonly value="${COOKIE_T972_ANCHOR}"></label>
      ${cookieV130PlanFieldsHtml(card)}
    </section>
    <section class="guru-t972-step" data-t972-step="preview">
      <h3>5. Предпросмотр и согласование</h3>
      <p>Попробуйте кнопки и проверьте состав окна настроек.</p>
      <div data-t972-preview>${guruCookieT972Preview(config, links)}</div>
      <div class="guru-cookie-overview" data-t972-approval>
        ${["approve", "upgrade"].includes(plan.next) ? cookieV130NextAction(plan) : ""}
      </div>
      <div><button type="button" class="small-btn" data-cookie-copy>Копировать настройки для Tilda</button></div>
      <span class="muted" data-cookie-copy-status role="status" hidden></span>
    </section>
    <section class="guru-t972-step" data-t972-step="publish">
      <h3>6. Публикация и проверка</h3>
      <ol>
        <li>Сохраните «Контент» блока T972. В «Настройки сайта» → «Шапка и подвал» назначьте общую страницу. Опубликуйте все страницы, на которых нужен баннер.</li>
        <li>Проверьте собственный код в Head сайта, Head страницы и блоках T123. Для встроенного скрипта задайте <code>type="text/plain"</code> и <code>data-tilda-cookie-type</code> со значением <code>analytics</code>, <code>advertising</code> или <code>custom</code> по назначению. Для внешнего скрипта собственной категории замените <code>src</code> на <code>data-src</code> и укажите <code>data-tilda-cookie-type="custom"</code>.</li>
        <li>Откройте опубликованную страницу в приватном окне и выполните проверку в Gate 2.</li>
      </ol>
      <div data-t972-verify>${plan.approval ? cookieV130VerificationLink() : ""}</div>
      <div><a href="${COOKIE_V130_TILDA_HELP}" target="_blank" rel="noopener noreferrer">Справка Tilda о T972 ↗</a></div>
      <div><a href="https://help-ru.tilda.cc/header-footer" target="_blank" rel="noopener noreferrer">Справка о шапке и подвале ↗</a></div>
    </section>
    <section class="guru-t972-step" data-t972-step="tools">
      <div data-cookie-gpt-slot></div>
      ${notes || row.body ? `<details class="guru-cookie-guide" data-ui-keeper-key="cookie-editor-options">
        <summary>Ранее сохранённые заметки</summary>${notes}
        ${row.body ? guruHubInlineFieldV507(card, 0, "body", row.body, "Ранее сохранённый текст", "", { row: true, multiline: true }) : ""}
      </details>` : ""}
    </section>
  </section>`;
}

function guruCookieT972Preview(config, links) {
  const { text } = config;
  const value = key => escapeHtml(text[key]);
  const button = (key, action) => `<button type="button" class="small-btn" data-t972-preview-action="${action}" data-t972-value="${key}">${value(key)}</button>`;
  return `<div class="guru-t972-preview" data-t972-view>
    <section data-t972-banner>
      <h4 data-t972-value="heading">${value("heading")}</h4>
      <p data-t972-value="intro">${value("intro")}</p>
      ${links.map((doc, index) => `<div><a href="${escapeAttr(doc.url)}" ${!index ? 'data-t972-value="policy"' : ""}
        target="_blank" rel="noopener noreferrer">${escapeHtml(doc.label)} ↗</a></div>`).join("")}
      <div class="guru-t972-preview-buttons">${button("accept", "accept")}${button("reject", "reject")}${button("settings", "settings")}</div>
    </section>
    <section data-t972-settings hidden>
      <h4 data-t972-value="settingsTitle">${value("settingsTitle")}</h4>
      <p data-t972-value="settingsIntro">${value("settingsIntro")}</p>
      ${config.categories.filter(category => category.enabled).map(category => `<label class="guru-t972-preview-choice">
        <input type="checkbox" data-t972-choice="${category.id}" ${category.id === "essential" ? "checked disabled" : ""}>
        <span><strong data-t972-value="${category.id}Title">${escapeHtml(category.title)}</strong>
          <small data-t972-value="${category.id}Description">${escapeHtml(category.description)}</small></span>
      </label>`).join("")}
      ${button("confirm", "confirm")}
    </section>
    ${config.widgetAlways ? '<button type="button" class="small-btn" data-t972-preview-action="reopen" data-t972-widget hidden>Открыть постоянный виджет</button>' : ""}
    <a href="${COOKIE_T972_ANCHOR}" data-t972-preview-action="reopen" data-t972-value="reopenLabel">${value("reopenLabel")}</a>
    <p class="muted" data-t972-choice-status role="status" hidden></p>
  </div>`;
}

function guruCookieT972Sync(editor) {
  const card = findCard(editor.closest("[data-card]")?.dataset.card);
  if (!card || !editor.isConnected) return;
  const plan = cookieV130Plan(card);
  if (!plan.config) return;
  const values = { ...plan.config.text, policy: plan.config.policy };
  for (const category of plan.config.categories) {
    values[category.id + "Title"] = category.title;
    values[category.id + "Description"] = category.description;
  }
  for (const element of editor.querySelectorAll("[data-t972-value]")) {
    element.textContent = (values[element.dataset.t972Value] || "") + (element.dataset.t972Value === "policy" ? " ↗" : "");
  }
  const approval = editor.querySelector("[data-t972-approval]");
  const showApproval = ["approve", "upgrade"].includes(plan.next);
  if (Boolean(approval.querySelector("[data-cookie-approve]")) !== showApproval)
    approval.innerHTML = showApproval ? cookieV130NextAction(plan) : "";
  const verify = editor.querySelector("[data-t972-verify]");
  if (Boolean(verify.querySelector("[data-cookie-open-verification]")) !== Boolean(plan.approval))
    verify.innerHTML = plan.approval ? cookieV130VerificationLink() : "";
}

function guruCookieT972Interact(control) {
  const view = control.closest("[data-t972-view]");
  if (!view) return;
  const action = control.dataset.t972PreviewAction;
  const banner = view.querySelector("[data-t972-banner]");
  const settings = view.querySelector("[data-t972-settings]");
  const widget = view.querySelector("[data-t972-widget]");
  const status = view.querySelector("[data-t972-choice-status]");
  banner.hidden = action !== "reopen";
  settings.hidden = action !== "settings";
  const showing = !banner.hidden || !settings.hidden;
  if (widget) widget.hidden = showing;
  status.hidden = showing;
  if (showing) {
    (action === "reopen" ? banner.querySelector("[data-t972-preview-action='settings']")
      : settings.querySelector("input:not(:disabled)") || settings.querySelector("button"))?.focus();
    return;
  }
  const choices = [...settings.querySelectorAll("input:not(:disabled)")];
  if (action === "accept" || action === "reject")
    choices.forEach(input => { input.checked = action === "accept"; });
  const names = choices.filter(input => input.checked).map(input => input.closest("label").querySelector("strong").textContent);
  status.textContent = names.length ? "Выбрано: " + names.join(", ") : "Выбраны только обязательные cookie.";
  (widget || view.querySelector('a[data-t972-preview-action="reopen"]'))?.focus();
}

function guruCookieBannerEditor(card, row) {
  const [intro, actions] = v22TemplateForCard(card).sections;
  const plan = cookieV130Plan(card);
  if (plan.config) return guruCookieT972Editor(card, row, plan);
  const active = guruCookieBannerActiveFields(card, actions);
  const policy = active.find(field => field.key.endsWith("_policy"));
  const buttons = active.filter(field => field !== policy);
  const archived = actions.fields.filter(field => !active.includes(field) && String(row.contextFields?.[field.key] || "").trim());
  const inline = (key, label, rows) => guruHubInlineFieldV507(card, 0, key, row.contextFields?.[key],
    label, "", { multiline: Boolean(rows), rows });
  const fieldHtml = field => inline(field.key, field.label, field.key.endsWith("_intro") ? 3 : undefined);
  return `<details class="guru-cookie-disclosure" data-ui-keeper-key="cookie-editor">
    <summary>${plan.mode === "none" ? "Сохранённые тексты" : "Макет баннера"}</summary>
    <section class="guru-cookie-editor" data-legal-page-model="cookie_banner">
    ${plan.mode === "none" ? "" : '<div data-cookie-gpt-slot></div>'}
    <div class="guru-cookie-model" data-cookie-text-model>
      <div class="guru-cookie-preview" data-v22-site-section="${escapeAttr(intro.key)}">${intro.fields.map(fieldHtml).join("")}</div>
      <div data-v22-site-section="${escapeAttr(actions.key)}">
        ${buttons.length ? `<div class="guru-cookie-preview guru-cookie-preview-actions">${buttons.map(fieldHtml).join("")}</div>` : ""}
        ${plan.documents.length ? `<div class="guru-cookie-source-links">${plan.documents.map((doc, index) => {
          const label = (index === 0 && row.contextFields?.[policy?.key]) || doc.name;
          return `<a href="${escapeAttr(doc.url)}" ${index ? "" : `data-cookie-policy-preview data-cookie-policy-default="${escapeAttr(doc.name)}"`}
            target="_blank" rel="noopener noreferrer">${escapeHtml(label)} ↗</a>`;
        }).join("")}</div>` : ""}
        ${policy ? `<details class="guru-cookie-guide" data-ui-keeper-key="cookie-button-text">
          <summary>Подпись ссылки на политику</summary>${fieldHtml(policy)}</details>` : ""}
      </div>
    </div>
    <div><button type="button" class="small-btn" data-cookie-copy>Копировать для сайта</button></div>
    <span class="muted" data-cookie-copy-status role="status" hidden></span>
    <details class="guru-cookie-guide" data-ui-keeper-key="cookie-editor-options"><summary>Дополнительные настройки</summary>
      ${[intro, actions].map((section, index) => `<fieldset class="guru-cookie-extra"><legend>${index ? "Кнопки и ссылка" : "Текст"}</legend>
        <label class="route-field"><span>Учитывать раздел при генерации ИИ</span><select data-page-context-card-id="${escapeAttr(card.id)}"
          data-page-context-index="0" data-page-context-key="${escapeAttr(section.key + "__mode")}">
          <option value="needed" ${v22SectionMode(row, section) !== "not_needed" ? "selected" : ""}>Да</option>
          <option value="not_needed" ${v22SectionMode(row, section) === "not_needed" ? "selected" : ""}>Нет</option>
        </select></label>
        ${inline(section.key + "__result", "Указание для черновика", 2)}
        ${inline(section.key + "__proof", "Дополнительный источник")}
      </fieldset>`).join("")}
      ${archived.length ? `<details class="guru-cookie-guide" data-cookie-archived><summary>Сохранённые подписи других действий</summary>
      <div class="guru-cookie-action-grid">${archived.map(fieldHtml).join("")}</div></details>` : ""}
    </details>
    ${row.body ? `<details class="guru-cookie-guide"><summary>Ранее сохранённый текст</summary>
      ${guruHubInlineFieldV507(card, 0, "body", row.body, "Текст", "Ранее сохранённое описание", { row: true, multiline: true })}</details>` : ""}
  </section></details>`;
}

const previousGate1LegalFields = gate1TypedFieldsHtml;
gate1TypedFieldsHtml = function (card) {
  const original = previousGate1LegalFields.apply(this, arguments);
  const kind = guruGate1LegalKind(card?.id);
  const editor = GATE1_LEGAL_EDITOR[kind];
  if (kind === "cookie_banner" && card.pageRows?.[0])
    return `<div class="guru-cookie-workspace">${guruCookieBannerEditor(card, card.pageRows[0])}${original}</div>`;
  if (!editor?.supplement || !card.pageRows?.[0]) return original;
  const details = '<details class="guru-hub-inline-compact-v507"><summary>' + escapeHtml(editor.supplement) +
    '</summary>' + original + '</details>';
  const row = card.pageRows[0];
  return '<div class="field-row page-structure-field-row">' +
    (editor.urlKey ? gate1PageStructureHtml(card) : v22RouteSectionsHtml(card, row, 0)) +
    details + '</div>';
};

const __guruDeliveryTemplateV1=v22TemplateForCard;
v22TemplateForCard=function(card){
  const template=__guruDeliveryTemplateV1.apply(this,arguments);
  const kind = guruGate1LegalKind(card?.id);
  if (kind) return { ...template, type: GATE1_LEGAL_EDITOR[kind].label,
    orientir: "Сверьте формулировки с подтверждёнными данными компании и настройками сайта.",
    sections: guruGate1LegalSections(card, template) };
  if(card?.id!=='card-28')return template;
  const sections=guruDeliverySectionsV1().map(section=>{const codes=guruTildaSavedCodesV528(guruTildaKeyV528(card.id,section.key));return codes?{...section,standard:guruTildaStandardV528(section.standard,codes)}:section;});
  return {...template,sections};
};

function guruDeliverySectionHtmlV1(card,row,index,section,legal=false,contentStatus="") {
  const base=v22RouteSectionHtml(card,row,index,section,false);
  const opening=base.match(/^<details[^>]*>/)?.[0]||'<details>';
  let summary=base.match(/<summary>[\s\S]*?<\/summary>/)?.[0]||'';
  if (contentStatus) {
    const badge = `<span class="status-pill status-${contentStatus}" data-delivery-content-status="${section.key}">${escapeHtml(STATUS_LABELS[contentStatus] || contentStatus)}</span>`;
    summary = summary.replace(/<span class="v22-section-status[^>]*>[^<]*<\/span>/, "").replace("</summary>", badge + "</summary>");
  }
  const hero=section.key==='delivery_hero_v1'||section.hero;
  const controls=section.fields.map(f=>{
    const key=f.key||f.field,value=f.kind==='row'?row[key]:row.contextFields?.[key];
    const field=guruHubInlineFieldV507(card,index,key,value,f.label,f.hint||'',{row:f.kind==='row',multiline:true});
    return f.kind==='row'?`<h1>${field}</h1>`:hero?`<p class="guru-blog-dek-v1">${field}</p>`:`<div><h3>${escapeHtml(f.label)}</h3>${field}</div>`;
  }).join('');
  const links=section.key==='delivery_contacts_v1'?guruDeliveryLinksV1():'';
  const crumbs=hero&&row.contextFields?.deliveryBreadcrumbsV1?`<nav aria-label="Хлебные крошки">${guruHubInlineFieldV507(card,index,'deliveryBreadcrumbsV1',row.contextFields.deliveryBreadcrumbsV1,'Хлебные крошки','Необязательная навигация')}</nav>`:'';
  const doc=hero?'https://help-ru.tilda.cc/cover':'https://tilda.cc/ru/answers/a/grid-on/';
  const selected=guruTildaSavedCodesV528(guruTildaKeyV528(card.id,section.key));
  const guide = legal ? `
      ${section.checklist?.length ? `<ul>${section.checklist.map(item => `<li>${escapeHtml(item)}</li>`).join("")}</ul>` : ""}
      <label class="route-field"><span>Нужна ли секция</span><select data-page-context-card-id="${escapeAttr(card.id)}" data-page-context-index="${index}" data-page-context-key="${escapeAttr(section.key + "__mode")}">
        <option value="needed" ${v22SectionMode(row, section) !== "not_needed" ? "selected" : ""}>Нужна</option>
        <option value="not_needed" ${v22SectionMode(row, section) === "not_needed" ? "selected" : ""}>Не нужна</option>
      </select></label>
      ${v22SectionMetaInput(card, index, row, section, "result", "Результат секции", "Коротко зафиксируйте проверку.", "textarea")}
      ${v22SectionMetaInput(card, index, row, section, "proof", "Доказательство", "Ссылка, скрин или короткое подтверждение.", "input")}` : "";
  const sectionKey = legal && !opening.includes("data-v22-site-section=") ? ` data-v22-site-section="${escapeAttr(section.key)}"` : "";
  const tag = opening.replace('<details','<details data-guru-inline-section-v506 data-delivery-section-v1' + sectionKey);
  return `${tag} ${summary}<div class="route-section-body v22-section-body guru-hub-inline-body-v507" style="grid-template-columns:minmax(0,1fr)">
    <button type="button" class="small-btn" data-delivery-copy-v1 style="justify-self:end">Копировать все</button>
    <div class="guru-hub-preview-page-v504 guru-hub-inline-editor-v507 guru-blog-page-v1">${crumbs}${hero?'':'<h2>'+escapeHtml(section.title.replace(/^\d+\. /,''))+'</h2>'}${controls}${links}${guruDeliveryReferencesV2(section.key)}</div>
    <details class="guru-hub-inline-compact-v507"><summary>Назначение и компонент</summary><p>${escapeHtml(section.task)}</p>${section.component ? "" : `<p><a href="${doc}" target="_blank" rel="noopener noreferrer">${hero?'Обложка · CR01':'Текстовый блок · TX01'} · пример компонента ↗</a>${selected?' · Выбрано в проекте: '+escapeHtml(selected.join(' / ')||'без кода'):''}</p>`}<p>${section.component ? "" : `Иерархия: ${hero?'H1 → краткое описание':'H2 раздела → H3 → текст и ссылки'}. `}${escapeHtml(section.standard)}</p>${guide}</details>
  </div></details>`;
}
function guruDeliveryLinksV1() {
  const names={company_details:'Сведения о продавце',offer:'Публичная оферта',returns:'Условия возврата',privacy:'Конфиденциальность'};
  const link=(url,label)=>guruBlogSafeLinkV1(url)?`<p><a href="${escapeAttr(url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)} ↗</a></p>`:'';
  const ctx=guruDeliveryContextV1();
  return ctx.sources.filter(s=>/contacts(?:Phone|Email|Address|Legal|Messengers)/.test(s.source)).map(s=>`<p>${escapeHtml(s.value)}</p>`).join('')+
    link(megaPlatformUrl('fixed','contacts',state),'Контакты продавца')+ctx.documents.map(d=>link(d.url,names[d.key])).join('');
}

document.addEventListener("input", event => {
  const input = event.target;
  const editor = input?.closest?.(".guru-t972-editor");
  if (editor && input.dataset.pageContextKey?.startsWith("legal_cookie_banner_")) {
    queueMicrotask(() => guruCookieT972Sync(editor));
    return;
  }
  if (input?.dataset?.pageContextKey !== "legal_cookie_banner_policy" || input.closest("[data-cookie-archived]")) return;
  const link = input.closest("[data-cookie-text-model]")?.querySelector("[data-cookie-policy-preview]");
  if (link) link.textContent = (input.value.trim() || link.dataset.cookiePolicyDefault) + " ↗";
});

document.addEventListener('click', (event) => {
  const previewControl = event.target?.closest?.("[data-t972-preview-action]");
  if (previewControl) {
    event.preventDefault();
    guruCookieT972Interact(previewControl);
    return;
  }
  const cookieCopy = event.target?.closest?.("[data-cookie-copy]");
  if (cookieCopy) {
    const controls = cookieCopy.closest(".guru-cookie-editor").querySelectorAll("[data-cookie-text-model] [data-page-context-key]");
    const card = findCard(cookieCopy.closest("[data-card]")?.dataset.card);
    const content = card?.pageRows?.[0]?.contextFields;
    const values = [...controls].map(control => String(content?.[control.dataset.pageContextKey] || "").trim()).filter(Boolean);
    const documents = cookieV130Docs(state).map(({ name, url }) => name + " — " + url);
    const plan = cookieV130Plan(card);
    const config = plan.config;
    const text = config ? [
      ...[...COOKIE_T972_WIDGET_FIELDS, COOKIE_T972_REOPEN_FIELD].map(([key, label]) => label + ": " + config.text[key]),
      ...config.categories.filter(c => c.enabled).map(c => c.title + "\n" + c.description), ...documents,
      "Подпись первой ссылки: " + config.policy,
      "Постоянный виджет: " + (config.widgetAlways ? "Включено" : "Выключено"),
      "Адрес ссылки для повторного открытия: " + config.reopenUrl,
    ].join("\n\n") : values.length ? [...values, ...documents].join("\n\n") : "";
    const status = cookieCopy.closest(".guru-cookie-editor").querySelector("[data-cookie-copy-status]");
    const report = message => { status.textContent = message; status.hidden = false; };
    if (!text) report("Добавьте текст или подпись для копирования.");
    else void g4sbV141CopyText(text).then(() => report("Текст скопирован."),
      () => report("Копирование недоступно. Выделите и скопируйте текст в поле."));
    return;
  }
  const button = event.target?.closest?.('[data-delivery-copy-v1]');
  const section = button?.closest('[data-delivery-section-v1]');
  const preview = section?.querySelector(':scope > .v22-section-body > .guru-hub-inline-editor-v507');
  if (!preview) return;
  event.preventDefault();
  event.stopPropagation();
  const text = [...preview.children].map((block) => {
    const control = block.querySelector('input, textarea');
    if (!control) return block.textContent.trim();
    const heading = block.querySelector('h3')?.textContent.trim();
    return [heading, control.value].filter((part) => part?.trim()).join('\n');
  }).filter(Boolean).join('\n\n');
  g4sbV141CopyText(text).catch((error) => console.error('Не удалось скопировать текст раздела', error));
});

const __guruDeliveryRoutesV1=v22RouteSectionsHtml;
v22RouteSectionsHtml=function(card,row,index){
  const kind = guruGate1LegalKind(card?.id);
  if (kind) {
    const editor = GATE1_LEGAL_EDITOR[kind];
    const sections = v22TemplateForCard(card).sections;
    const visual = sections.map(section => guruDeliverySectionHtmlV1(card, row, index, section, true));
    const existingBody = row.body ? `<details class="guru-hub-inline-compact-v507"><summary>Ранее сохранённый текст</summary>
      ${guruHubInlineFieldV507(card, index, "body", row.body, "Текст", "Ранее сохранённое описание страницы", { row: true, multiline: true })}</details>` : "";
    return `<div class="product-card-seven-v253 guru-hub-page-groups-v503" data-legal-page-model="${escapeAttr(kind)}">
      <section class="product-card-group-v253 product-card-group-first-v253"><h3>Первый экран</h3>${visual[0]}</section>
      <section class="product-card-group-v253 product-card-group-content-v253"><h3>Контент ниже по скроллу</h3>${visual.slice(1).join("")}${existingBody}
      ${editor.urlKey ? guruPageHeadingSectionV513(card, row, index) + v22SeoSnippetSection(card, row, index, false) +
        (editor.existingTemplate ? v22FinalCtaSection(card, row, index, false) : "") +
        v22TechnicalControlHtml(card, row, index) : ""}</section>
      ${guruGate1LegalSourcesHtml(kind)}
    </div>`;
  }
  if(card?.id!=='card-28')return __guruDeliveryRoutesV1.apply(this,arguments);
  const content = new Map(guruDeliveryContentV1(row).map(section => [section.key, section.status]));
  const sections = v22TemplateForCard(card).sections;
  const visual = sections.map(section => guruDeliverySectionHtmlV1(card, row, index, section, false, content.get(section.key)));
  return `<div class="product-card-seven-v253 guru-hub-page-groups-v503" data-delivery-model-v1>
    <section class="product-card-group-v253 product-card-group-first-v253"><h3>Первый экран</h3>${visual[0]}</section>
    <section class="product-card-group-v253 product-card-group-content-v253"><h3>Контент ниже по скроллу</h3>${visual.slice(1).join('')}${guruPageHeadingSectionV513(card,row,index)}${v22SeoSnippetSection(card,row,index,false)}${v22TechnicalControlHtml(card,row,index)}</section>
    <details class="guru-hub-inline-compact-v507"><summary>Правовые основания и ограничения</summary>
      <p>Основания сверены 25.11.2026. Тексты — проект условий, юридическая проверка и публикация не выполняются автоматически. Коммерческие условия подтверждает продавец. Применимость к услугам и индивидуальным заказам проверяется отдельно.</p>
      <p>Закон № 2300-1: статьи 10, 18, 19, 22, 26.1. <a href="https://pravo.gov.ru/proxy/ips/?docbody=&amp;nd=102014512" target="_blank" rel="noopener noreferrer">Текст закона ↗</a></p>
      <p>Правила № 657 действуют с 01.09.2026; № 2463 заменён. <a href="https://publication.pravo.gov.ru/document/0001202606010077" target="_blank" rel="noopener noreferrer">Роспотребнадзор ↗</a></p>
      <p>КС РФ № 7-П от 17.02.2026: дистанционный возврат качественного товара способом по выбору покупателя, допускающим проверку продавцом; не требовать только личной поездки. <a href="https://www.ksrf.ru/doc/KSRFDecision889199.pdf" target="_blank" rel="noopener noreferrer">Постановление ↗</a></p>
      <p>Это модель на общих компонентах GURU. Точные шрифты и размеры зависят от настроек опубликованной страницы Tilda. Мобильное представление адаптируется к ширине окна.</p>
    </details></div>`;
};
