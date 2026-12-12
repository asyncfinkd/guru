//! «Проверить страницы» of «Юридическая защита · Компания» (legacy `legalTerms` / `legalPageText` in
//! `site-check.cjs` and `g2LegalRun`): the published HTML of each document page is fetched on the site's own
//! names and searched for fixed markers. Only booleans leave the check, never page text.
//! Rules: docs/domain/01-gates-0-2.md «Юридическая защита · Компания» → «Проверка страниц».

use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::legal_protection::Marker;
use crate::site_check::FailureCode;

/// The whole check (legacy `diagnose` defaults): 30 s, 5 s per hop, 80 requests, 40 pages, 1 MiB a page.
pub const TOTAL_MS: u64 = 30_000;
pub const HOP_MS: u64 = 5_000;
pub const MAX_REQUESTS: u32 = 80;
pub const MAX_PAGES: usize = 40;
pub const MAX_BYTES: usize = 1_048_576;
/// Pages are fetched by this many workers at once.
pub const WORKERS: usize = 3;

/// The stored answer for one page address (legacy `legalCheckV1.pages[key]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct PageCheck {
    /// Where the redirects ended.
    pub url: String,
    /// The final HTTP status; none when no answer came.
    pub code: Option<u16>,
    /// HTTP 200 over HTTPS.
    pub available: bool,
    /// The markers found; none when the body could not be read as HTML.
    pub legal: Option<Vec<Marker>>,
    pub error: Option<FailureCode>,
    pub checked_at: DateTime<Utc>,
}

/// The fetched answer a [`PageCheck`] is made from.
#[derive(Debug, Clone, Default)]
pub struct Response {
    pub url: String,
    pub code: Option<u16>,
    pub error: Option<FailureCode>,
    /// The run exhausted its budget before attempting this URL.
    pub deferred: bool,
    pub content_type: String,
    /// Decoded text; `None` when cut at [`MAX_BYTES`], compressed or not decodable.
    pub body: Option<String>,
    /// The `X-Robots-Tag` header.
    pub robots: String,
}

/// The verdict on a fetched page (legacy `diagnose` for `pageOnly` + `legalTerms`).
pub fn page_check(r: &Response, at: DateTime<Utc>) -> PageCheck {
    let https = r.url.starts_with("https://");
    let ok = r.error.is_none() && r.code == Some(200);
    let legal = match &r.body {
        Some(body) if ok && is_html(&r.content_type, body) => Some(markers(body)),
        _ => None,
    };
    PageCheck {
        url: r.url.clone(),
        code: r.code,
        available: ok && https,
        legal,
        error: r.error,
        checked_at: at,
    }
}

fn is_html(content_type: &str, body: &str) -> bool {
    static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)<(?:html|head|body)\b"));
    let t = content_type.to_ascii_lowercase();
    (t.contains("text/html") || t.contains("application/xhtml+xml")) && TAG.is_match(body)
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("a fixed pattern compiles")
}

/// The readable text of the markup (legacy `legalPageText` with the `<noscript>` fallback kept): comments,
/// scripts, styles, templates and SVG removed, tags turned into spaces, entities decoded, spaces collapsed.
pub fn page_text(html: &str) -> String {
    static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?(?:-->|$)"));
    static OPEN: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?i)<(script|style|template|svg)\b[^>]*>"));
    static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]*>"));
    static NBSP: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)&nbsp;"));
    static SPACE: LazyLock<Regex> = LazyLock::new(|| re(r"\s+"));
    // Legacy reads the first 1 048 576 UTF-16 units; characters are the nearest measure here.
    let markup: String = match html.char_indices().nth(MAX_BYTES) {
        Some((i, _)) => html[..i].to_owned(),
        None => html.to_owned(),
    };
    let s = COMMENT.replace_all(&markup, " ");
    let s = strip_blocks(&s, &OPEN);
    let s = TAG.replace_all(&s, " ");
    let s = NBSP.replace_all(&s, " ");
    let s = decode_entities(&s);
    SPACE.replace_all(&s, " ").into_owned()
}

/// Removes each `<script|style|template|svg …>` up to its own closing tag (or the end), left to right.
pub(crate) fn strip_blocks(s: &str, open: &Regex) -> String {
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(c) = open.captures_at(s, at) {
        let whole = c.get(0).expect("group 0");
        out.push_str(&s[at..whole.start()]);
        out.push(' ');
        let name = c[1].to_ascii_lowercase();
        let close = re(&format!(r"(?i)</{name}\s*>"));
        at = close.find_at(s, whole.end()).map_or(s.len(), |m| m.end());
    }
    out.push_str(&s[at..]);
    out
}

/// `&amp;`, `&quot;`, `&apos;`, `&lt;`, `&gt;` and numeric references (legacy `decodeEntities`).
pub fn decode_entities(s: &str) -> String {
    static ENTITY: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?i)&(#x[0-9a-f]+|#[0-9]+|amp|quot|apos|lt|gt);"));
    ENTITY
        .replace_all(s, |c: &regex::Captures| {
            let n = &c[1];
            let all = c[0].to_owned();
            if let Some(num) = n.strip_prefix('#') {
                let v = match num.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => num.parse::<u32>().ok(),
                };
                return v
                    .filter(|v| *v > 0)
                    .and_then(char::from_u32)
                    .map_or(all, String::from);
            }
            match n.to_ascii_lowercase().as_str() {
                "amp" => "&",
                "quot" => "\"",
                "apos" => "'",
                "lt" => "<",
                _ => ">",
            }
            .to_owned()
        })
        .into_owned()
}

/// The fixed patterns (legacy `LEGAL_TERMS`). A lookahead `(?!x)` at the end of an alternative is written
/// `(?:[^x]|$)`: for a yes/no search it is the same. `\b` is the ASCII boundary, `\d` ASCII digits, as in JS.
const PATTERNS: [(Marker, &str); 32] = [
    (
        Marker::Pd,
        r"(?i)персональн\S*\s+данн|personal data|პერსონალურ",
    ),
    (Marker::Operator, r"(?i)оператор|controller"),
    (
        Marker::Company,
        r"(?i)(?:^|[^а-яё])(?:ООО|ОАО|ПАО|АО|ИП)(?:[^а-яё]|$)|индивидуальн\S*\s+предпринимател|общество\s+с\s+ограниченной|(?-u:\b)(?:LLC|Ltd|GmbH|Inc|S\.?A\.?S?|B\.?V\.?|LLP|PLC)(?-u:\b)|შპს|ინდმეწარმე",
    ),
    (
        Marker::Inn,
        r"(?i)ИНН[\s:№.]*[0-9]{10}(?:[0-9]{2})?(?:[^0-9]|$)",
    ),
    (
        Marker::Ogrn,
        r"(?i)ОГРН(?:ИП)?[\s:№.]*[0-9]{13}(?:[0-9]{2})?(?:[^0-9]|$)",
    ),
    (
        Marker::Regno,
        r"(?i)(?-u:\b)(?:VAT|USt-?IdNr|tax\s*(?:id|number)|registration\s*(?:no|number)|company\s*(?:no|number)|register(?:ed)?\s*(?:no|number|court)|Handelsregister|identification\s*(?:code|number))(?-u:\b)|საიდენტიფიკაციო|ИНН|ОГРН|БИН",
    ),
    (
        Marker::Email,
        r"(?i)[a-z0-9._%+-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}",
    ),
    (
        Marker::Phone,
        r"\+[0-9][0-9\s().-]{7,16}[0-9]|(?:^|[^0-9])8\s?\(?[0-9]{3}\)?[\s-]?[0-9]{3}[\s-]?[0-9]{2}[\s-]?[0-9]{2}(?:[^0-9]|$)",
    ),
    (
        Marker::Address,
        r"(?i)адрес|address|მისამართ|(?:^|\s)г\.\s?[А-ЯЁ]|(?:^|\s)ул\.\s",
    ),
    (
        Marker::Purposes,
        r"(?i)цел(?:ь|и|ей|ям|ях)(?:[^а-яё]|$)|purpose|მიზნ",
    ),
    (
        Marker::Rights,
        r"(?i)прав[ао]\s+(?:субъект|пользовател|на\s)|права(?:[^а-яё]|$)|rights|უფლებ",
    ),
    (
        Marker::Retention,
        r"(?i)срок\S*\s+(?:хранени|обработк|действи)|retention|retain|storage period|შენახვ",
    ),
    (Marker::Cookies, r"(?i)cookie|куки"),
    (
        Marker::Law152,
        r"(?i)152\s*-?\s*ФЗ|О\s+персональных\s+данных",
    ),
    (Marker::Consent, r"(?i)согласи[еяю]|consent|თანხმობ"),
    (
        Marker::Withdraw,
        r"(?i)отзыв\S*\s+(?:\S+\s+)?согласи|отозвать|withdraw",
    ),
    (
        Marker::LegalBasis,
        r"(?i)правов\S*\s+основани|основани\S*\s+(?:для\s+)?обработк|legal basis|lawful basis|article\s*6",
    ),
    (
        Marker::Recipients,
        r"(?i)получател|третьим\s+лицам|третьих\s+лиц|передач\S*\s+(?:данных|персональных|третьим)|recipient|third part",
    ),
    (
        Marker::Complaint,
        r"(?i)роскомнадзор|надзорн|supervisory authority|lodge a complaint|data protection authority|жалоб",
    ),
    (
        Marker::SiteRules,
        r"(?i)пользовательск\S*\s+соглашени|(?:правил[а-яё]*|условия)\s+(?:пользования|использования)(?:[^а-яё]|$)",
    ),
    (
        Marker::UserDuties,
        r"(?i)права\s+и\s+обязанност|обязанност\S*\s+(?:пользовател|владельц)",
    ),
    (
        Marker::ModerationRules,
        r"(?i)модерац|порядок\s+мониторинга",
    ),
    (
        Marker::UserAppeals,
        r"(?i)рассмотрени\S*\s+(?:обращени|жалоб)|порядок\s+(?:подачи\s+)?(?:обращени|жалоб)",
    ),
    (
        Marker::Offer,
        r"(?i)оферт|договор|terms and conditions|terms of (?:sale|service|use)|условия\s+(?:продажи|использования|оказания)",
    ),
    (
        Marker::Price,
        r"(?i)цен[аыуеой](?:[^а-яё]|$)|стоимост|price|ფას",
    ),
    (Marker::Payment, r"(?i)оплат|payment|გადახდ"),
    (
        Marker::Delivery,
        r"(?i)доставк|delivery|shipping|срок\S*\s+(?:исполнени|оказани|выполнени)|მიწოდებ",
    ),
    (Marker::Returns, r"(?i)возврат|return|refund|დაბრუნებ"),
    (
        Marker::Period,
        r"(?i)[0-9]+\s*(?:календарн\S*\s+|рабоч\S*\s+)?(?:дн(?:я|ей)|день|days?)|семи\s+дней|четырнадцати\s+дней",
    ),
    (
        Marker::Days14,
        r"(?i)14\s*(?:календарн\S*\s+)?(?:дн(?:я|ей)|days?)|четырнадцати\s+дней|fourteen days",
    ),
    (
        Marker::WithdrawalRight,
        r"(?i)право\s+на\s+отказ|отказ\S*\s+от\s+(?:договора|товара|услуг)|right of withdrawal|right to withdraw|withdrawal form|cancellation (?:right|policy)",
    ),
    (
        Marker::Refund,
        r"(?i)возврат\S*\s+(?:денежн|средств|оплат|деньги)|refund|დაბრუნებ",
    ),
];

/// The markers found in the markup (legacy `legalTerms`).
pub fn markers(html: &str) -> Vec<Marker> {
    static COMPILED: LazyLock<Vec<(Marker, Regex)>> =
        LazyLock::new(|| PATTERNS.iter().map(|(m, p)| (*m, re(p))).collect());
    let text = page_text(html);
    COMPILED
        .iter()
        .filter(|(_, r)| r.is_match(&text))
        .map(|(m, _)| *m)
        .collect()
}

/// The found and missing markers among those `required` (legacy `g2LegalVerdict`).
pub fn split(check: Option<&PageCheck>, required: &[Marker]) -> (Vec<Marker>, Vec<Marker>) {
    let legal = check.and_then(|c| c.legal.as_deref()).unwrap_or_default();
    required.iter().partition(|m| legal.contains(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(html: &str) -> Vec<Marker> {
        markers(html)
    }

    /// docs/domain/01-gates-0-2.md «Проверка страниц»: text only, no scripts, styles, comments or tags.
    #[test]
    fn legal_check_page_text() {
        let html = "<html><head><style>.a{color:red}</style><script>var x='ИНН 1234567890';</script></head>\
                    <body><!-- ООО hidden --><p>Политика&nbsp;обработки&#32;&laquo;данных&raquo; &amp; cookie</p>\
                    <svg><text>оферта</text></svg><template>оплата</template><noscript>Согласие</noscript></body></html>";
        assert_eq!(
            page_text(html).trim(),
            "Политика обработки &laquo;данных&raquo; & cookie Согласие"
        );
        assert_eq!(
            decode_entities("&#x41;&#66;&LT;&#0;&#xD800;"),
            "AB<&#0;&#xD800;"
        );
        // An unclosed block runs to the end.
        assert_eq!(page_text("a<script>b").trim(), "a");
    }

    /// docs/domain/01-gates-0-2.md «Проверка страниц»: the markers.
    #[test]
    fn legal_check_markers() {
        let html = "<body><h1>Политика обработки персональных данных</h1><p>Оператор: ООО «Ромашка», \
                    ИНН 7701234567, ОГРН 1027700132195. Email: info@example.ru, тел. +7 (495) 123-45-67. \
                    Адрес: г. Москва. Цели обработки. Права субъекта. Срок хранения. Файлы cookie. 152-ФЗ. \
                    Отзыв согласия. Передача третьим лицам. Роскомнадзор.</p></body>";
        let m = found(html);
        for x in [
            Marker::Pd,
            Marker::Operator,
            Marker::Company,
            Marker::Inn,
            Marker::Ogrn,
            Marker::Regno,
            Marker::Email,
            Marker::Phone,
            Marker::Address,
            Marker::Purposes,
            Marker::Rights,
            Marker::Retention,
            Marker::Cookies,
            Marker::Law152,
            Marker::Consent,
            Marker::Withdraw,
            Marker::Recipients,
            Marker::Complaint,
        ] {
            assert!(m.contains(&x), "{x:?}");
        }
        assert!(!m.contains(&Marker::Days14));
        // «АО» inside a word is not a company; an 11-digit ИНН is not an ИНН.
        let m = found("<p>КАОЛИН ИНН 77012345678</p>");
        assert!(!m.contains(&Marker::Company));
        assert!(!m.contains(&Marker::Inn));
        assert!(m.contains(&Marker::Regno));
        // A 12-digit ИНН (ИП) and the ASCII boundary of «LLC».
        let m = found("<p>ИНН: 770123456789 Acme LLC</p>");
        assert!(m.contains(&Marker::Inn) && m.contains(&Marker::Company));
        assert!(!found("<p>LLCX</p>").contains(&Marker::Company));
        // Case-insensitive Cyrillic, «цели» but not «целиком».
        assert!(found("<p>ЦЕЛИ</p>").contains(&Marker::Purposes));
        assert!(!found("<p>целиком</p>").contains(&Marker::Purposes));
        // Offer and returns.
        let m = found(
            "<p>Публичная оферта. Цена, оплата, доставка. Возврат денежных средств в течение 14 дней.</p>",
        );
        for x in [
            Marker::Offer,
            Marker::Price,
            Marker::Payment,
            Marker::Delivery,
            Marker::Returns,
            Marker::Period,
            Marker::Days14,
            Marker::Refund,
        ] {
            assert!(m.contains(&x), "{x:?}");
        }
        // A Russian mobile number written with 8.
        assert!(found("<p>звоните 8 (900) 123-45-67</p>").contains(&Marker::Phone));
    }

    /// docs/domain/01-gates-0-2.md «Проверка страниц»: available, HTML and the readable body.
    #[test]
    fn legal_check_page_check() {
        let at = Utc::now();
        let mut r = Response {
            url: "https://a.ru/policy".into(),
            code: Some(200),
            content_type: "text/html; charset=utf-8".into(),
            body: Some("<html><body>cookie</body></html>".into()),
            ..Default::default()
        };
        let c = page_check(&r, at);
        assert!(c.available);
        assert_eq!(c.legal, Some(vec![Marker::Cookies]));
        r.content_type = "application/pdf".into();
        assert_eq!(page_check(&r, at).legal, None);
        r.content_type = "text/html".into();
        r.body = None;
        let c = page_check(&r, at);
        assert!(c.available && c.legal.is_none());
        r.code = Some(404);
        assert!(!page_check(&r, at).available);
        r.code = Some(200);
        r.url = "http://a.ru/policy".into();
        assert!(!page_check(&r, at).available);
        let (f, m) = split(
            Some(&page_check(
                &Response {
                    url: "https://a.ru/".into(),
                    code: Some(200),
                    content_type: "text/html".into(),
                    body: Some("<body>cookie</body>".into()),
                    ..Default::default()
                },
                at,
            )),
            &[Marker::Cookies, Marker::Pd],
        );
        assert_eq!((f, m), (vec![Marker::Cookies], vec![Marker::Pd]));
    }
}
