//! «Футер: навигация, доверие и юридическая база · Компания» of «Структура сайта — аудит»
//! (docs/domain/01-gates-0-2.md «Футер · Компания»; legacy `guruSiteChromeFooterProposalV499`,
//! `guruSiteChromeFooterAssessmentV499`, `guruFooterRowReadinessHtmlV499`, `guruSiteChromeSellerV499`).

use std::collections::BTreeMap;

use serde::Serialize;
use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::platform::{Decision as Rule, LegalLabel, LegalPage, LegalRow, Question};
use crate::site_audit::AuditCard;
use crate::site_audit_chrome::{CHECK_PREFIX, checked};

/// «Что показать в футере».
pub const CONTACT_SOCIAL: &str = "contact_social";
/// Legacy hand-set statuses «Публичная оферта · статус» / «Условия возврата · статус» ("" or "ready").
pub const OFFER_STATUS: &str = "offer_status";
pub const RETURN_STATUS: &str = "return_status";

pub fn valid_key(key: &str) -> bool {
    [CONTACT_SOCIAL, OFFER_STATUS, RETURN_STATUS].contains(&key)
        || key
            .strip_prefix(CHECK_PREFIX)
            .is_some_and(|k| !k.is_empty() && k.len() <= 80)
}

pub fn check_value(key: &str, value: &str) -> bool {
    if key.starts_with(CHECK_PREFIX) {
        return ["", "yes"].contains(&value);
    }
    if [OFFER_STATUS, RETURN_STATUS].contains(&key) {
        return ["", "ready"].contains(&value);
    }
    true
}

/// A site link the footer may show (`guruSiteChromeValidUrlV497`).
pub fn valid_url(value: &str) -> bool {
    crate::site_audit_delivery::valid_url(value)
}

/// Why a footer item is not ready, and where to fix it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = FooterReason)]
pub enum Reason {
    /// «Условие применимости «…» без ответа.» → «Ответьте в Платформе».
    Question { question: Question },
    /// «Для «<page>» отсутствует корректный URL.» → «Укажите URL в Платформе».
    Url { page: LegalPage },
    /// «Результат аудита «<card>» не подтверждён.» → «Проверьте публикацию и отметьте «Реализовано»».
    Confirm { card: AuditCard },
    /// «Телефон компании не указан.»
    Phone,
    /// «Электронная почта компании не указана.»
    Email,
    /// «Адрес продавца не указан.»
    Address,
    /// «В реквизитах продавца не хватает: …» (`name`, `inn`, `ogrn`).
    Seller { missing: Vec<String> },
    /// «Нет отметки для «…».» → «Проверьте наличие на сайте и поставьте отметку».
    Unmarked { key: String },
    /// «Не решено, нужна ли страница.»
    PageNeeded,
    /// «У страницы нет URL.»
    PageUrl,
    /// ««<section>»: не заполнено — <fields>.» of the hub or a category page.
    Section {
        page: SectionPage,
        section: String,
        missing: Vec<String>,
    },
    /// «Для витрины нет категорий.» → «Добавьте категорию в Паспорте проекта».
    NoCategories,
    /// «У категории «…» отсутствует корректный URL.» → «Укажите URL категории в Платформе».
    ShowcaseUrl { name: String },
    /// «Для витрины не заполнено описание или текст кнопки категории «…».»
    ShowcaseText { name: String },
    /// «В коллекции ещё нет товаров или услуг.» → «Добавьте товары или услуги в Платформе».
    NoProducts,
    /// ««…»: нет описания.» → «Заполнить описание».
    ProductDescription { name: String },
    /// ««…»: не указан URL.» / «указан некорректный URL».
    ProductUrl { name: String, invalid: bool },
    /// The «Доставка / гарантии» status sentence.
    Delivery {
        message: crate::site_audit_delivery::Message,
    },
    /// «Проверка настроек cookie не завершена.» → «Завершите проверку баннера».
    CookieSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SectionPage {
    Hub,
    Category,
}

/// A footer group, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// «Навигация».
    Navigation,
    /// «Покупателям».
    Buyers,
    /// «Юридическая информация».
    Legal,
    /// «Контакты и доверие».
    Contacts,
    /// «Нижняя строка футера».
    Seller,
}

/// A footer item. Categories follow «Каталог» with `parent` = "catalog".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub group: Group,
    /// `catalog`, `category:<id>`, `on_order`, `about`, `blog`, `delivery`, `payment`, `legal:<page>`,
    /// `legal:cookie_policy`, `legal:cookie_settings`, `legal:seller_line`, `contacts`, `social`, `reviews`.
    pub key: String,
    pub parent: Option<String>,
    /// The hub's, a category's or the cookie link's own name; the web names the rest.
    pub name: Option<String>,
    pub page: Option<LegalPage>,
    /// `None` → no status pill.
    pub status: Option<BlockStatus>,
    pub url: String,
    pub show_url: bool,
    /// The Gate 0 label of a legal row.
    pub note: Option<LegalLabel>,
    /// Optional items need no check and do not block.
    pub optional: bool,
    /// `Some(false)` → its source is not ready.
    pub complete: Option<bool>,
    /// «Не хватает данных».
    pub missing_data: bool,
    /// Copyable text (contacts, seller line).
    pub copy_text: Option<String>,
    pub blockers: Vec<Reason>,
    /// The card the item comes from.
    pub card: Option<AuditCard>,
    /// Why a page «в работе» is not ready (first shown, the rest folded).
    pub reasons: Vec<Reason>,
}

impl Item {
    pub fn new(group: Group, key: &str) -> Item {
        Item {
            group,
            key: key.to_owned(),
            parent: None,
            name: None,
            page: None,
            status: None,
            url: String::new(),
            show_url: true,
            note: None,
            optional: false,
            complete: None,
            missing_data: false,
            copy_text: None,
            blockers: vec![],
            card: None,
            reasons: vec![],
        }
    }
}

/// Contacts of the «Контакты» card.
#[derive(Debug, Clone, Default)]
pub struct Contacts {
    pub legal: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}

/// A value that only says «nothing» is empty (`guruSiteChromeContactValueV499`).
pub fn contact_value(value: &str) -> String {
    let text = value.trim();
    let lower = text.to_lowercase();
    let dashes = !text.is_empty()
        && text
            .chars()
            .all(|c| matches!(c, '-' | '—' | '–' | '.' | ' ' | '…'));
    let words = [
        "нет",
        "нет данных",
        "не заполнен",
        "не заполнена",
        "не заполнено",
        "не указан",
        "не указана",
        "не указано",
        "н/д",
    ];
    if dashes || words.contains(&lower.as_str()) {
        String::new()
    } else {
        text.to_owned()
    }
}

impl Contacts {
    pub fn clean(self) -> Contacts {
        Contacts {
            legal: contact_value(&self.legal),
            address: contact_value(&self.address),
            phone: contact_value(&self.phone),
            email: contact_value(&self.email),
        }
    }
}

fn boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| c.is_whitespace() || ",;.(".contains(c))
}

/// The digits after `label` (start or `[\s,;.(]` before it; `[:№-]` and spaces after it) when their
/// count is one of `lens`.
fn number_after(chars: &[char], lower: &[char], label: &str, lens: &[usize]) -> Option<String> {
    let label: Vec<char> = label.chars().collect();
    let mut i = 0;
    while i + label.len() <= lower.len() {
        if lower[i..i + label.len()] == label[..] && boundary(i.checked_sub(1).map(|j| chars[j])) {
            let mut j = i + label.len();
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && ":№-".contains(chars[j]) {
                j += 1;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
            }
            let start = j;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if lens.contains(&(j - start)) {
                return Some(chars[start..j].iter().collect());
            }
        }
        i += 1;
    }
    None
}

/// «Наименование: …» / «ФИО ИП: …» at the start of a line or after `;` / `,`.
fn explicit_name(legal: &str) -> Option<String> {
    for part in legal.split(['\n', ';', ',']) {
        let t = part.trim_start_matches([' ', '\t']);
        let lower = t.to_lowercase();
        for label in ["наименование организации", "наименование", "фио ип", "фио"]
        {
            if let Some(rest) = lower.strip_prefix(label) {
                let rest_orig = &t[t.len() - rest.len()..];
                if let Some(value) = rest_orig.trim_start_matches([' ', '\t']).strip_prefix(':') {
                    // The value runs to the end of the line.
                    let start = legal.find(value).unwrap_or(0);
                    let line = legal[start..].split('\n').next().unwrap_or_default();
                    return Some(line.trim_start_matches([' ', '\t']).to_owned());
                }
            }
        }
    }
    None
}

/// The text before the first «ИНН» / «ОГРН» / «ОГРНИП» / «КПП» token.
fn before_ids(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = text.to_lowercase().chars().collect();
    let tokens: [Vec<char>; 4] = ["огрнип", "огрн", "инн", "кпп"].map(|t| t.chars().collect());
    for i in 0..lower.len() {
        if !boundary(i.checked_sub(1).map(|j| chars[j])) && i != 0 {
            continue;
        }
        for t in &tokens {
            if lower.len() >= i + t.len() && lower[i..i + t.len()] == t[..] {
                let next = chars.get(i + t.len());
                if next
                    .is_none_or(|c| c.is_whitespace() || ":№-".contains(*c) || c.is_ascii_digit())
                {
                    let before: String = chars[..i].iter().collect();
                    return before
                        .trim_end_matches(|c: char| c.is_whitespace() || ",;.(".contains(c))
                        .to_owned();
                }
            }
        }
    }
    text.trim_end_matches(|c: char| c.is_whitespace() || ",;.(".contains(c))
        .to_owned()
}

/// «Нижняя строка футера»: «© <year> <name>. ИНН …, ОГРН … , <address>».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seller {
    pub text: String,
    pub complete: bool,
    /// `name`, `inn`, `ogrn`.
    pub missing: Vec<String>,
}

pub fn seller(contacts: &Contacts, year: i32) -> Seller {
    let legal = contacts.legal.trim();
    let legal = {
        let lower = legal.to_lowercase();
        match lower.strip_prefix("реквизиты") {
            Some(rest) if rest.trim_start().starts_with(':') => {
                let rest = &legal[legal.len() - rest.len()..];
                rest.trim_start()
                    .trim_start_matches(':')
                    .trim_start()
                    .to_owned()
            }
            _ => legal.to_owned(),
        }
    };
    let chars: Vec<char> = legal.chars().collect();
    let lower: Vec<char> = legal.to_lowercase().chars().collect();
    let inn = number_after(&chars, &lower, "инн", &[10, 12]);
    let ogrnip = number_after(&chars, &lower, "огрнип", &[15]);
    let ogrn = number_after(&chars, &lower, "огрн", &[13]);
    let name = contact_value(&before_ids(
        &explicit_name(&legal).unwrap_or_else(|| legal.clone()),
    ));
    let address = contact_value(&contacts.address);
    let registration = ogrnip
        .as_ref()
        .map(|n| format!("ОГРНИП {n}"))
        .or_else(|| ogrn.as_ref().map(|n| format!("ОГРН {n}")));
    let details: Vec<String> = [
        inn.as_ref().map(|n| format!("ИНН {n}")),
        registration.clone(),
    ]
    .into_iter()
    .flatten()
    .chain((!address.is_empty()).then(|| address.clone()))
    .collect();
    let text: Vec<String> = [
        (!name.is_empty()).then(|| format!("© {year} {name}")),
        (!details.is_empty()).then(|| details.join(", ")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut missing = vec![];
    if name.is_empty() {
        missing.push("name".to_owned());
    }
    if inn.is_none() {
        missing.push("inn".to_owned());
    }
    if registration.is_none() {
        missing.push("ogrn".to_owned());
    }
    Seller {
        text: text.join(". "),
        complete: !name.is_empty()
            && inn.is_some()
            && registration.is_some()
            && !address.is_empty(),
        missing,
    }
}

/// The card a legal row is audited in.
pub fn legal_card(page: LegalPage) -> Option<AuditCard> {
    Some(match page {
        LegalPage::CompanyDetails => AuditCard::Contacts,
        LegalPage::Privacy => AuditCard::Privacy,
        LegalPage::DataConsent => AuditCard::DataConsent,
        LegalPage::CookieBanner => AuditCard::Cookie,
        LegalPage::Offer => AuditCard::LegalOffer,
        LegalPage::UserAgreement => AuditCard::LegalUserAgreement,
        LegalPage::Returns => AuditCard::LegalReturns,
        _ => return None,
    })
}

/// A card's status and whether it is marked «Реализовано».
#[derive(Debug, Clone, Copy)]
pub struct CardState {
    pub status: BlockStatus,
    pub implemented: bool,
}

/// What the footer reads from the project.
pub struct Input<'a> {
    /// «Каталог» (then its categories), «На заказ», «О нас», «Блог» from the header proposal.
    pub navigation: Vec<Item>,
    pub rows: &'a [LegalRow],
    /// The Platform «Реквизиты компании» URL (not the contacts fallback).
    pub company_details_url: &'a str,
    pub contacts_url: &'a str,
    pub contacts: Contacts,
    pub card: &'a dyn Fn(AuditCard) -> CardState,
    /// The privacy card's page is «Готово».
    pub privacy_ready: bool,
    pub fields: &'a BTreeMap<String, String>,
    /// Blocking Gate 0 questions without an answer.
    pub open_questions: &'a [Question],
    pub cookie_policy: Option<String>,
    /// The agreed T972 reopen link: its caption and the banner status.
    pub cookie_settings: Option<(String, BlockStatus)>,
    pub year: i32,
}

fn row(rows: &[LegalRow], page: LegalPage) -> Option<&LegalRow> {
    rows.iter().find(|r| r.page == page)
}

fn filled(r: &LegalRow) -> bool {
    !r.url.trim().is_empty()
}

/// docs «Футер · Предложение для этого проекта» (`guruSiteChromeFooterProposalV499`).
pub fn items(input: &Input) -> Vec<Item> {
    let rows = input.rows;
    let fields = input.fields;
    let questions: Vec<Reason> = input
        .open_questions
        .iter()
        .map(|q| Reason::Question { question: *q })
        .collect();
    let mut out: Vec<Item> = input
        .navigation
        .iter()
        .filter(|i| {
            i.parent.is_some() || !i.url.is_empty() || i.key == "catalog" || i.key == "about"
        })
        .cloned()
        .map(|mut i| {
            i.group = Group::Navigation;
            i
        })
        .collect();

    // «Покупателям».
    let delivery = row(rows, LegalPage::Delivery);
    let payment = row(rows, LegalPage::Payment);
    let shown = |r: Option<&LegalRow>| r.is_some_and(|r| filled(r) || r.decision == Rule::Required);
    let (show_delivery, show_payment) = (shown(delivery), shown(payment));
    if let (true, Some(d)) = (show_delivery, delivery) {
        let combined = show_payment && payment.is_some_and(|p| p.url == d.url);
        let complete = valid_url(&d.url);
        let mut i = Item::new(Group::Buyers, "delivery");
        i.status = Some((input.card)(AuditCard::Delivery).status);
        i.card = Some(AuditCard::Delivery);
        i.url = d.url.clone();
        i.complete = Some(complete);
        if !complete {
            i.blockers.push(Reason::Url {
                page: LegalPage::Delivery,
            });
        }
        i.optional = d.decision != Rule::Required
            && !(combined && payment.is_some_and(|p| p.decision == Rule::Required));
        out.push(i);
    }
    if let (true, Some(p)) = (show_payment, payment)
        && (!show_delivery || delivery.is_none_or(|d| d.url != p.url))
    {
        let complete = valid_url(&p.url);
        let mut i = Item::new(Group::Buyers, "payment");
        i.status = Some(BlockStatus::NotStarted);
        i.url = p.url.clone();
        i.complete = Some(complete);
        if !complete {
            i.blockers.push(Reason::Url {
                page: LegalPage::Payment,
            });
        }
        i.optional = p.decision != Rule::Required;
        out.push(i);
    }

    // «Юридическая информация».
    let required = |page| row(rows, page).is_some_and(|r| r.decision == Rule::Required);
    let seller_required = required(LegalPage::CompanyDetails);
    for page in [
        LegalPage::CompanyDetails,
        LegalPage::Privacy,
        LegalPage::Offer,
        LegalPage::Returns,
        LegalPage::DataConsent,
    ] {
        let Some(r) = row(rows, page) else { continue };
        let keep = match page {
            LegalPage::DataConsent => r.decision == Rule::Required,
            LegalPage::Returns if r.services_only && !filled(r) => false,
            LegalPage::CompanyDetails => {
                r.decision == Rule::Required || !input.company_details_url.trim().is_empty()
            }
            _ => r.decision == Rule::Required || filled(r),
        };
        if !keep {
            continue;
        }
        let card = legal_card(page);
        let state = card.map(|c| (input.card)(c));
        let implemented = state.is_some_and(|s| s.implemented);
        let manual = match page {
            LegalPage::Offer => fields.get(OFFER_STATUS),
            LegalPage::Returns => fields.get(RETURN_STATUS),
            _ => None,
        }
        .is_some_and(|v| v == "ready");
        let status = if r.decision == Rule::Unknown {
            BlockStatus::InProgress
        } else if manual {
            BlockStatus::Ready
        } else {
            state.map_or(BlockStatus::NotStarted, |s| s.status)
        };
        let source_ready = match page {
            LegalPage::CompanyDetails => true,
            LegalPage::Privacy => input.privacy_ready || implemented,
            LegalPage::Offer | LegalPage::Returns => manual || implemented,
            _ => state.is_some_and(|s| s.status == BlockStatus::Ready) || implemented,
        };
        let has_url = valid_url(&r.url);
        let mut i = Item::new(Group::Legal, &format!("legal:{}", page_key(page)));
        i.page = Some(page);
        i.url = r.url.clone();
        i.status = Some(status);
        i.note = Some(r.label);
        i.card = card;
        if !has_url {
            i.blockers.push(Reason::Url { page });
        }
        if r.decision == Rule::Unknown {
            i.blockers.extend(questions.iter().cloned());
        }
        if !source_ready && let Some(c) = card {
            i.blockers.push(Reason::Confirm { card: c });
        }
        i.optional =
            r.decision != Rule::Required || (page == LegalPage::Returns && r.services_only);
        i.complete = Some(source_ready && has_url);
        out.push(i);
    }
    if required(LegalPage::CookieBanner) {
        if let Some(url) = &input.cookie_policy {
            let mut i = Item::new(Group::Legal, "legal:cookie_policy");
            i.url = url.clone();
            i.status = Some(BlockStatus::NotStarted);
            i.optional = true;
            out.push(i);
        }
        if let Some((name, status)) = &input.cookie_settings {
            let mut i = Item::new(Group::Legal, "legal:cookie_settings");
            i.name = Some(name.clone());
            i.url = crate::site_audit_cookie::REOPEN_URL.to_owned();
            i.status = Some(*status);
            i.optional = true;
            i.card = Some(AuditCard::Cookie);
            out.push(i);
        }
    }
    if let Some(r) = row(rows, LegalPage::UserAgreement)
        && !r.in_offer
        && (filled(r) || r.decision == Rule::Required)
    {
        let mut i = Item::new(Group::Legal, "legal:user_agreement");
        i.page = Some(LegalPage::UserAgreement);
        i.url = r.url.clone();
        i.status = Some((input.card)(AuditCard::LegalUserAgreement).status);
        i.card = Some(AuditCard::LegalUserAgreement);
        i.optional = true;
        i.note = Some(r.label);
        out.push(i);
    }

    // «Контакты и доверие».
    let c = &input.contacts;
    if seller_required
        || !input.contacts_url.is_empty()
        || !c.phone.is_empty()
        || !c.email.is_empty()
    {
        let complete = !c.phone.is_empty() && !c.email.is_empty();
        let mut i = Item::new(Group::Contacts, "contacts");
        i.status = Some((input.card)(AuditCard::Contacts).status);
        i.card = Some(AuditCard::Contacts);
        i.url = input.contacts_url.to_owned();
        i.show_url = !input.contacts_url.is_empty();
        i.complete = Some(complete);
        i.missing_data = !complete;
        if c.phone.is_empty() {
            i.blockers.push(Reason::Phone);
        }
        if c.email.is_empty() {
            i.blockers.push(Reason::Email);
        }
        i.optional = !seller_required;
        let copy: Vec<&str> = [c.phone.as_str(), c.email.as_str()]
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect();
        i.copy_text = (!copy.is_empty()).then(|| copy.join(" · "));
        out.push(i);
    }
    for key in ["social", "reviews"] {
        let mut i = Item::new(Group::Contacts, key);
        i.optional = true;
        out.push(i);
    }

    // «Нижняя строка футера».
    if seller_required {
        let s = seller(c, input.year);
        let mut i = Item::new(Group::Seller, "legal:seller_line");
        i.status = Some(if s.complete {
            BlockStatus::Ready
        } else {
            BlockStatus::NotStarted
        });
        i.complete = Some(s.complete);
        i.missing_data = !s.complete;
        i.show_url = false;
        i.copy_text = (!s.text.is_empty()).then(|| s.text.clone());
        if !s.missing.is_empty() {
            i.blockers.push(Reason::Seller { missing: s.missing });
        }
        if c.address.is_empty() {
            i.blockers.push(Reason::Address);
        }
        out.push(i);
    }
    out
}

fn page_key(page: LegalPage) -> String {
    serde_plain(page)
}

fn serde_plain<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// «Проверки футера» (`guruFooterReasonsV499`): unanswered blocking questions, the blockers of
/// incomplete required items, then required items without a check.
pub fn checks(
    items: &[Item],
    fields: &BTreeMap<String, String>,
    open_questions: &[Question],
) -> Vec<Reason> {
    let required: Vec<&Item> = items.iter().filter(|i| !i.optional).collect();
    open_questions
        .iter()
        .map(|q| Reason::Question { question: *q })
        .chain(
            required
                .iter()
                .filter(|i| i.complete == Some(false))
                .flat_map(|i| i.blockers.iter().cloned()),
        )
        .chain(
            required
                .iter()
                .filter(|i| !checked(fields, &i.key))
                .map(|i| Reason::Unmarked { key: i.key.clone() }),
        )
        .collect()
}

/// The pill of «Реквизиты и готовность документов» (`guruSiteChromeLegalStatusV497`).
pub fn legal_status(items: &[Item]) -> BlockStatus {
    let legal: Vec<&Item> = items
        .iter()
        .filter(|i| i.key.starts_with("legal:") && !i.optional)
        .collect();
    if legal.is_empty() {
        BlockStatus::NotRequired
    } else if legal.iter().all(|i| i.complete == Some(true)) {
        BlockStatus::Ready
    } else {
        BlockStatus::NotStarted
    }
}

/// Why a row «в работе» is not ready (`guruFooterRowReadinessHtmlV499`) when the page gives no reasons
/// of its own: its blockers, else the open questions of an unknown rule, else «не подтверждён».
pub fn row_reasons(item: &Item, unknown_rule: bool, open_questions: &[Question]) -> Vec<Reason> {
    if !item.blockers.is_empty() {
        return item.blockers.clone();
    }
    match item.card {
        Some(AuditCard::CatalogHub | AuditCard::Categories) | None => vec![],
        Some(card) => {
            let questions: Vec<Reason> = if unknown_rule {
                open_questions
                    .iter()
                    .map(|q| Reason::Question { question: *q })
                    .collect()
            } else {
                vec![]
            };
            if questions.is_empty() {
                vec![Reason::Confirm { card }]
            } else {
                questions
            }
        }
    }
}

/// The category id of a `category:<id>` key.
pub fn category_id(key: &str) -> Option<Uuid> {
    key.strip_prefix(crate::site_audit_chrome::CATEGORY_PREFIX)
        .and_then(|id| Uuid::parse_str(id).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{LegalAnswers, legal_rows};

    fn contacts(legal: &str, address: &str) -> Contacts {
        Contacts {
            legal: legal.into(),
            address: address.into(),
            phone: "+7 900".into(),
            email: "a@b.ru".into(),
        }
    }

    #[test]
    fn site_audit_footer_seller_line() {
        let s = seller(
            &contacts(
                "ООО «Ромашка», ИНН 7700000000, ОГРН 1027700000000",
                "Москва",
            ),
            2026,
        );
        assert_eq!(
            s.text,
            "© 2026 ООО «Ромашка». ИНН 7700000000, ОГРН 1027700000000, Москва"
        );
        assert!(s.complete && s.missing.is_empty());
        let s = seller(
            &contacts(
                "Реквизиты: ИП Иванов И. И. ИНН 770000000000 ОГРНИП 304770000000000",
                "",
            ),
            2026,
        );
        assert_eq!(
            s.text,
            "© 2026 ИП Иванов И. И. ИНН 770000000000, ОГРНИП 304770000000000"
        );
        assert!(!s.complete, "no address");
        let s = seller(&contacts("Наименование: ООО Тест\nКПП 1", ""), 2026);
        assert_eq!(s.text, "© 2026 ООО Тест");
        assert_eq!(s.missing, ["inn", "ogrn"]);
        assert_eq!(
            seller(&contacts("—", ""), 2026).missing,
            ["name", "inn", "ogrn"]
        );
        assert_eq!(contact_value(" не указано "), "");
        assert_eq!(contact_value("Н/Д"), "");
    }

    fn state(_: AuditCard) -> CardState {
        CardState {
            status: BlockStatus::NotStarted,
            implemented: false,
        }
    }

    #[test]
    fn site_audit_footer_items() {
        let fields = BTreeMap::new();
        let rows = legal_rows(&LegalAnswers::default(), &BTreeMap::new());
        let mut catalog = Item::new(Group::Navigation, "catalog");
        catalog.status = Some(BlockStatus::InProgress);
        let about = Item::new(Group::Navigation, "about");
        let blog = Item::new(Group::Navigation, "blog");
        let input = Input {
            navigation: vec![catalog, about, blog],
            rows: &rows,
            company_details_url: "",
            contacts_url: "",
            contacts: Contacts::default(),
            card: &state,
            privacy_ready: false,
            fields: &fields,
            open_questions: &[Question::ProcessesPersonalData],
            cookie_policy: None,
            cookie_settings: None,
            year: 2026,
        };
        let items = items(&input);
        let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
        // Without answers no legal row is required: navigation (blog without URL dropped) and trust.
        assert_eq!(keys, ["catalog", "about", "social", "reviews"]);
        let reasons = checks(&items, &fields, input.open_questions);
        assert_eq!(
            reasons[0],
            Reason::Question {
                question: Question::ProcessesPersonalData
            }
        );
        assert_eq!(
            reasons[1],
            Reason::Unmarked {
                key: "catalog".into()
            }
        );
        assert_eq!(legal_status(&items), BlockStatus::NotRequired);
        let mut f = BTreeMap::new();
        f.insert("check:catalog".to_owned(), "yes".to_owned());
        f.insert("check:about".to_owned(), "yes".to_owned());
        assert_eq!(checks(&items, &f, &[]), []);
        let mut legal = Item::new(Group::Legal, "legal:privacy");
        legal.card = Some(AuditCard::Privacy);
        assert_eq!(
            row_reasons(&legal, false, &[]),
            [Reason::Confirm {
                card: AuditCard::Privacy
            }]
        );
        assert_eq!(
            row_reasons(&legal, true, &[Question::Audience]),
            [Reason::Question {
                question: Question::Audience
            }]
        );
    }

    #[test]
    fn site_audit_footer_legal_rows() {
        let answers = LegalAnswers {
            processes_personal_data: Some(true),
            data_basis: Some(crate::platform::DataBasis::Contract),
            audience: Some(crate::platform::Audience::B2c),
            sale_type: Some(crate::platform::SaleType::ShippedGoods),
            distance_goods: Some(true),
            ..Default::default()
        };
        let mut fixed = BTreeMap::new();
        fixed.insert("privacy".to_owned(), "https://a.ru/privacy".to_owned());
        let rows = legal_rows(&answers, &fixed);
        let fields: BTreeMap<String, String> =
            [(OFFER_STATUS.to_owned(), "ready".to_owned())].into();
        let implemented = |c: AuditCard| CardState {
            status: BlockStatus::Ready,
            implemented: c == AuditCard::Privacy,
        };
        let input = Input {
            navigation: vec![],
            rows: &rows,
            company_details_url: "",
            contacts_url: "",
            contacts: contacts("ООО А ИНН 7700000000 ОГРН 1027700000000", "Москва"),
            card: &implemented,
            privacy_ready: false,
            fields: &fields,
            open_questions: &[],
            cookie_policy: None,
            cookie_settings: None,
            year: 2026,
        };
        let items = items(&input);
        let item = |k: &str| items.iter().find(|i| i.key == k).unwrap();
        assert_eq!(item("legal:privacy").complete, Some(true));
        let offer = item("legal:offer");
        assert_eq!(
            (offer.status, offer.complete),
            (Some(BlockStatus::Ready), Some(false))
        );
        assert_eq!(
            offer.blockers,
            [Reason::Url {
                page: LegalPage::Offer
            }]
        );
        assert!(item("delivery").blockers.contains(&Reason::Url {
            page: LegalPage::Delivery
        }));
        let line = item("legal:seller_line");
        assert_eq!(line.status, Some(BlockStatus::Ready));
        assert!(item("contacts").complete == Some(true) && !item("contacts").optional);
        assert_eq!(legal_status(&items), BlockStatus::NotStarted);
        assert!(valid_key("check:legal:offer") && valid_key(OFFER_STATUS));
        assert!(check_value(RETURN_STATUS, "ready") && !check_value(RETURN_STATUS, "x"));
    }
}
