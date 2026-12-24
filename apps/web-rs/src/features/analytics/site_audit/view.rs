//! View helpers of «Структура сайта — аудит». Port of `site-audit-view.ts`,
//! `isCtaKey` and the draft rules of `useSiteAuditText`. No status math here.

use guru_contracts::BlockStatus;
use percent_encoding::percent_decode_str;

use crate::forms::serial_save::js_trim;

/// «3 фактоида»: three inputs while the text has exactly three lines (or is
/// empty), else one text area.
pub fn facts(raw: &str) -> Option<[String; 3]> {
    if raw.is_empty() {
        return Some(Default::default());
    }
    let last = raw.matches('\n').count();
    let lines = raw.split('\n').enumerate().map(|(i, line)| {
        // A line break is `\r?\n`; the last line has none after it.
        let line = if i < last {
            line.strip_suffix('\r').unwrap_or(line)
        } else {
            line
        };
        line.to_owned()
    });
    lines.collect::<Vec<_>>().try_into().ok()
}

/// Joins the three facts back; all empty → "".
pub fn join_facts(values: &[String]) -> String {
    let joined = values.join("\n");
    if js_trim(&joined).is_empty() {
        String::new()
    } else {
        joined
    }
}

/// Characters of a category description, as the «N симв.» meter counts them.
pub fn char_count(value: &str) -> usize {
    value.chars().count()
}

/// The first section that is not ready: it is opened initially.
pub fn first_open(statuses: impl IntoIterator<Item = BlockStatus>) -> Option<usize> {
    statuses
        .into_iter()
        .position(|status| status != BlockStatus::Ready)
}

/// What «Товары A-B из N» shows: a page, or with «Показать ещё» the first ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub page: u32,
    pub shown: u32,
    pub more: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pagination {
    pub pages: u32,
    pub size: u32,
    pub page: u32,
    pub shown: u32,
    pub start: u32,
    pub end: u32,
}

/// Pages of at most twelve products, of nearly the same size.
pub fn pagination(total: u32, current: Shown) -> Pagination {
    let pages = total.div_ceil(12).max(1);
    let size = total.div_ceil(pages);
    let page = current.page.max(1).min(pages);
    let shown = current.shown.max(size).min(total);
    let (start, end) = match (total, current.more) {
        (0, _) => (0, 0),
        (_, true) => (1, shown),
        _ => ((page - 1) * size + 1, (page * size).min(total)),
    };
    Pagination {
        pages,
        size,
        page,
        shown,
        start,
        end,
    }
}

/// The codes of a template label such as «Tilda: BF504 + T183/T188» or
/// «ST340 / ST340A / ST340B»; a bare number takes the previous code's letters.
pub fn tilda_codes(label: &str) -> Vec<String> {
    let source: Vec<char> = without_prefix(label).chars().collect();
    let run = |from: usize, max: usize, test: fn(&char) -> bool| {
        source[from..]
            .iter()
            .take(max)
            .take_while(|c| test(c))
            .count()
    };
    let mut codes = Vec::new();
    let mut prefix = String::new();
    let mut at = 0;
    while at < source.len() {
        let letters = run(at, 5, char::is_ascii_alphabetic);
        let digits = run(at + letters, 5, char::is_ascii_digit);
        if digits < 2 {
            at += 1;
            continue;
        }
        let number = at + letters;
        let end = number + digits + run(number + digits, 1, char::is_ascii_alphabetic);
        if letters > 0 {
            prefix = source[at..number].iter().collect();
        }
        let code = prefix
            .chars()
            .chain(source[number..end].iter().copied())
            .collect::<String>()
            .to_ascii_uppercase();
        if !codes.contains(&code) {
            codes.push(code);
        }
        at = end;
    }
    codes
}

/// The label without `Tilda :` at its start.
fn without_prefix(label: &str) -> &str {
    let rest = match label.get(..5) {
        Some(start) if start.eq_ignore_ascii_case("tilda") => js_trim(&label[5..]),
        _ => return label,
    };
    rest.strip_prefix(':').unwrap_or(label)
}

/// Whether the section's Tilda label names a block whose codes can be edited.
pub fn is_tilda_block(label: &str) -> bool {
    !label.to_lowercase().starts_with("не блок tilda")
}

/// The path of an uploaded image: `/api/projects/<id>/site-images/<image>`.
fn uploaded(value: &str) -> Option<&str> {
    let rest = value.strip_prefix("/api/projects/")?;
    let (project, rest) = rest.split_once('/')?;
    let image = rest.strip_prefix("site-images/")?;
    let image = image.split(['/', '#']).next().unwrap_or_default();
    if project.is_empty() || image.is_empty() {
        return None;
    }
    let end = image.as_ptr() as usize - value.as_ptr() as usize + image.len();
    Some(&value[..end])
}

pub fn is_uploaded(value: &str) -> bool {
    uploaded(js_trim(value)).is_some()
}

/// An image value as `<img src>`: http(s), a site path or a data image; an
/// uploaded image is read from the API. Anything else shows nothing.
pub fn image_src(value: &str, api_origin: &str) -> String {
    let value = js_trim(value);
    if let Some(path) = uploaded(value) {
        return format!(
            "{}{path}",
            api_origin.strip_suffix('/').unwrap_or(api_origin)
        );
    }
    let lower = value.to_ascii_lowercase();
    let web = lower.starts_with("http://") || lower.starts_with("https://");
    let path = value.starts_with('/') && !value.starts_with("//");
    let data = ["png", "jpeg", "webp", "gif"]
        .iter()
        .any(|kind| lower.starts_with(&format!("data:image/{kind};base64,")));
    if web || path || data {
        value.to_owned()
    } else {
        String::new()
    }
}

/// The file name of an uploaded image (shown under the preview), else "".
pub fn uploaded_name(value: &str) -> String {
    let value = js_trim(value);
    if uploaded(value).is_none() {
        return String::new();
    }
    let name = value.split('#').nth(1).unwrap_or_default();
    // `decodeURIComponent` refuses a `%` without two hexadecimal digits.
    let malformed = name
        .split('%')
        .skip(1)
        .any(|rest| rest.len() < 2 || !rest.as_bytes()[..2].iter().all(u8::is_ascii_hexdigit));
    if malformed {
        return String::new();
    }
    percent_decode_str(name)
        .decode_utf8()
        .map(|name| name.into_owned())
        .unwrap_or_default()
}

/// `page-semantics-<page title>.csv`.
pub fn semantics_file_name(name: &str) -> String {
    let lower = name.to_lowercase();
    let words = lower.split(|c: char| !c.is_alphanumeric());
    let slug = words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() { "page" } else { &slug };
    format!("page-semantics-{slug}.csv")
}

/// A page field that takes a CTA: its key names a CTA or a button.
pub fn is_cta_key(key: &str) -> bool {
    const OTHER: [&str; 12] = [
        "target",
        "url",
        "link",
        "mode",
        "status",
        "present",
        "implemented",
        "flag",
        "note",
        "check",
        "enabled",
        "needed",
    ];
    let key = key.to_lowercase();
    (key.contains("cta") || key.contains("button")) && !OTHER.iter().any(|word| key.contains(word))
}

/// Retains text entered or submitted after an earlier inline save.
#[derive(Debug, Default)]
pub struct Draft {
    edited: bool,
    submitted: Vec<String>,
}

impl Draft {
    pub fn edit(&mut self) {
        self.edited = true;
    }

    /// A new saved value arrived: whether the field shows it. A newer draft or
    /// a queued edit stays when an older save is confirmed.
    pub fn confirm(&mut self, value: &str) -> bool {
        let known = self.submitted.iter().position(|saved| saved == value);
        self.submitted
            .drain(..known.map_or(self.submitted.len(), |at| at + 1));
        !self.edited && self.submitted.is_empty()
    }

    pub fn submit(&mut self, next: &str) {
        self.edited = false;
        if self.submitted.last().map(String::as_str) != Some(next) {
            self.submitted.push(next.to_owned());
        }
    }

    /// The field lost the focus: whether `next` has to be submitted.
    pub fn blur(&mut self, next: &str, value: &str) -> bool {
        let changed_since = self.edited && self.submitted.last().is_some_and(|last| last != next);
        self.edited = false;
        next != value || changed_since
    }
}

/// Digits as «+7 (999) 123-45-67», as far as they are typed.
pub fn phone_mask(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return String::new();
    }
    let local = digits.strip_prefix(['7', '8']).unwrap_or(&digits);
    let local = &local[..local.len().min(10)];
    if local.is_empty() {
        return "+7".to_owned();
    }
    let part = |from: usize, to: usize| &local[from..to.min(local.len())];
    let mut out = format!("+7 ({}", part(0, 3));
    if local.len() >= 3 {
        out.push(')');
    }
    for (from, to, sign) in [(3, 6, ' '), (6, 8, '-'), (8, 10, '-')] {
        if local.len() > from {
            out.push(sign);
            out.push_str(part(from, to));
        }
    }
    out
}

fn unix_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The cards of a list text: blocks split by an empty line, else its lines.
pub fn site_cards(raw: &str) -> Vec<String> {
    let text = unix_lines(raw);
    let lines: Vec<&str> = js_trim(&text).split('\n').collect();
    let blank = |line: &&str| line.chars().all(|c| c == ' ' || c == '\t');
    let cards: Vec<String> = if lines.iter().any(blank) {
        lines.split(blank).map(|block| block.join("\n")).collect()
    } else {
        lines.into_iter().map(str::to_owned).collect()
    };
    let cards = cards.iter().map(|card| js_trim(card).to_owned());
    cards.filter(|card| !card.is_empty()).collect()
}

/// The list text of edited cards, the inverse of `site_cards`.
pub fn join_site_cards<S: AsRef<str>>(cards: &[S]) -> String {
    let cards = cards.iter().map(|card| unix_lines(card.as_ref()));
    let cards = cards.map(|card| js_trim(&card).to_owned());
    let kept: Vec<String> = cards.filter(|card| !card.is_empty()).collect();
    let several = kept.iter().any(|card| card.contains('\n'));
    kept.join(if several { "\n\n" } else { "\n" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockStatus::*;

    #[test]
    fn products_are_split_into_pages_of_nearly_the_same_size() {
        let of = |total, page, shown, more| {
            let of = pagination(total, Shown { page, shown, more });
            (of.pages, of.size, of.start, of.end)
        };
        assert_eq!(of(30, 1, 0, false), (3, 10, 1, 10));
        assert_eq!(of(30, 3, 0, false), (3, 10, 21, 30));
        assert_eq!(of(30, 1, 20, true), (3, 10, 1, 20));
        assert_eq!(of(13, 9, 0, false), (2, 7, 8, 13));
        assert_eq!(of(13, 1, 14, true), (2, 7, 1, 13));
        assert_eq!(of(5, 1, 0, false), (1, 5, 1, 5));
        assert_eq!(of(0, 1, 0, false), (1, 0, 0, 0));
    }

    #[test]
    fn three_lines_are_three_facts() {
        let three = |a: &str, b: &str, c: &str| Some([a, b, c].map(str::to_owned));
        assert_eq!(facts(""), three("", "", ""));
        assert_eq!(
            facts("10 лет\n500 клиентов\r\n3 города"),
            three("10 лет", "500 клиентов", "3 города")
        );
        assert_eq!(facts("a\nb\nc\r"), three("a", "b", "c\r"));
        assert_eq!(facts("одна строка"), None);
        assert_eq!(facts("1\n2\n3\n4"), None);
        let join = |values: [&str; 3]| join_facts(&values.map(str::to_owned));
        assert_eq!(join(["a", "", "c"]), "a\n\nc");
        assert_eq!(join(["", " ", ""]), "");
    }

    #[test]
    fn counts_characters_and_finds_the_first_open_section() {
        assert_eq!(char_count("Пицца 🍕"), 7);
        assert_eq!(first_open([Ready, InProgress, NotStarted]), Some(1));
        assert_eq!(first_open([Ready]), None);
    }

    #[test]
    fn reads_the_codes_of_a_template_label() {
        for (label, codes) in [
            ("Tilda: BF504 + T183/T188", vec!["BF504", "T183", "T188"]),
            (
                "ST305N / ST340 · альт. SV402 / TE210",
                vec!["ST305N", "ST340", "SV402", "TE210"],
            ),
            ("CN102+BF310N+CR12", vec!["CN102", "BF310N", "CR12"]),
            ("ST340 / 341 / ST340", vec!["ST340", "ST341"]),
            ("tilda : st340a", vec!["ST340A"]),
            ("ABCDEFG12", vec!["CDEFG12"]),
            ("7 1234567", vec!["12345", "67"]),
            ("код Tilda требует уточнения", vec![]),
        ] {
            assert_eq!(tilda_codes(label), codes, "{label}");
        }
        assert!(is_tilda_block("код Tilda требует уточнения"));
        assert!(!is_tilda_block("Не блок Tilda · настройки"));
    }

    #[test]
    fn image_values() {
        let value = "/api/projects/p/site-images/i#%D0%A4%D0%BE%D1%82%D0%BE.png";
        let api = "https://api.test";
        assert_eq!(
            image_src(value, "https://api.test/"),
            "https://api.test/api/projects/p/site-images/i"
        );
        assert!(is_uploaded(&format!(" {value} ")));
        assert_eq!(uploaded_name(value), "Фото.png");
        assert_eq!(uploaded_name("/api/projects/p/site-images/i#50%"), "");
        assert_eq!(uploaded_name("/api/projects/p/site-images/i"), "");
        assert_eq!(uploaded_name("https://x.ru/a.png#b"), "");
        for shown in ["https://x.ru/a.png", "HTTP://x.ru", "/img/a.png", "/"] {
            assert_eq!(image_src(shown, api), shown);
        }
        assert_eq!(
            image_src("data:image/webp;base64,AA", api),
            "data:image/webp;base64,AA"
        );
        for hidden in [
            "javascript:alert(1)",
            "//x.ru/a.png",
            "x.png",
            "data:text/html,",
        ] {
            assert_eq!(image_src(hidden, api), "", "{hidden}");
        }
    }

    #[test]
    fn names_the_exported_file_after_the_page() {
        assert_eq!(
            semantics_file_name("Каталог (Хаб)"),
            "page-semantics-каталог-хаб.csv"
        );
        assert_eq!(semantics_file_name("  "), "page-semantics-page.csv");
    }

    #[test]
    fn cta_keys() {
        for key in ["primary_button", "final_CTA", "process_button"] {
            assert!(is_cta_key(key), "{key}");
        }
        for key in ["h1", "cta_target", "button_url", "cta_present"] {
            assert!(!is_cta_key(key), "{key}");
        }
    }

    #[test]
    fn a_later_edit_survives_the_answer_to_an_earlier_save() {
        let mut draft = Draft::default();
        assert!(draft.confirm("5 000 ₽"));
        draft.edit();
        assert!(draft.blur("6 000 ₽", "5 000 ₽"));
        draft.submit("6 000 ₽");
        draft.edit();
        assert!(!draft.confirm("6 000 ₽"));
        assert!(draft.blur("7 000 ₽", "6 000 ₽"));
        draft.submit("7 000 ₽");
        assert!(draft.confirm("7 000 ₽"));
        assert!(draft.confirm("8 000 ₽"));
        assert!(!draft.blur("8 000 ₽", "8 000 ₽"));
    }

    #[test]
    fn a_second_submitted_value_stays_while_the_first_is_confirmed() {
        for next in ["5 000 ₽", "7 000 ₽"] {
            let mut draft = Draft::default();
            draft.submit("6 000 ₽");
            draft.edit();
            // Also back to the value that is still shown as saved.
            assert!(draft.blur(next, "5 000 ₽"), "{next}");
            draft.submit(next);
            assert!(!draft.confirm("6 000 ₽"));
            assert!(draft.confirm(next));
        }
    }

    #[test]
    fn masks_a_phone_while_it_is_typed() {
        let masks = [
            ("", ""),
            ("abc", ""),
            ("8", "+7"),
            ("9", "+7 (9"),
            ("+7 (999", "+7 (999)"),
            ("89991234", "+7 (999) 123-4"),
            ("9991234567", "+7 (999) 123-45-67"),
            ("+7 999 123 45 67 89", "+7 (999) 123-45-67"),
        ];
        for (raw, mask) in masks {
            assert_eq!(phone_mask(raw), mask, "{raw}");
        }
    }

    #[test]
    fn a_list_text_is_cards_and_back() {
        assert!(site_cards(" \n ").is_empty());
        assert_eq!(site_cards("a\r\n b \rc"), ["a", "b", "c"]);
        assert_eq!(site_cards("a\nb\n \t\n\n\nc\n"), ["a\nb", "c"]);
        assert_eq!(join_site_cards(&["a", " ", "b "]), "a\nb");
        assert_eq!(join_site_cards(&["a\r\nb", "", "c"]), "a\nb\n\nc");
    }
}
