//! The Markdown subset of the live step guides. Port of `markdown.ts`:
//! headings `#`–`####`, paragraphs with explicit hard breaks, ordered and
//! bulleted lists nested by indent, pipe tables, fenced and inline code, links,
//! bold and bare URLs. A line «[[project]] note» is the «Данные выбранного
//! проекта» box.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Strong(String),
    Code(String),
    Link { label: String, href: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    pub text: Vec<Inline>,
    pub children: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: usize,
        text: Vec<Inline>,
    },
    Code(String),
    Paragraph(Vec<Vec<Inline>>),
    List {
        ordered: bool,
        start: u32,
        items: Vec<ListItem>,
    },
    Table {
        head: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Project(String),
}

fn unescape(source: &str) -> String {
    source.replace("\\*", "*").replace("\\.", ".")
}

/// `` `code` ``: the token and its length.
fn code(rest: &str) -> Option<(Inline, usize)> {
    let body = rest.strip_prefix('`')?;
    let end = body.find('`').filter(|end| *end > 0)?;
    Some((Inline::Code(body[..end].to_owned()), end + 2))
}

/// `[label](https://…)`.
fn named_link(rest: &str) -> Option<(Inline, usize)> {
    let body = rest.strip_prefix('[')?;
    let end = body.find(']').filter(|end| *end > 0)?;
    let target = body[end + 1..].strip_prefix('(')?;
    let close = target.find(|c: char| c == ')' || c.is_whitespace())?;
    let href = &target[..close];
    let host = href
        .strip_prefix("https://")
        .or_else(|| href.strip_prefix("http://"))?;
    if host.is_empty() || !target[close..].starts_with(')') {
        return None;
    }
    let link = Inline::Link {
        label: body[..end].to_owned(),
        href: href.replace("\\&", "&"),
    };
    Some((link, end + close + 4))
}

/// `**bold**`.
fn strong(rest: &str) -> Option<(Inline, usize)> {
    let body = rest.strip_prefix("**")?;
    let end = body.find('*').filter(|end| *end > 0)?;
    body[end..]
        .starts_with("**")
        .then(|| (Inline::Strong(unescape(&body[..end])), end + 4))
}

/// A bare URL keeps its trailing punctuation outside the link.
fn bare_link(rest: &str) -> Option<(Inline, usize)> {
    let scheme = ["https://", "http://"]
        .into_iter()
        .find(|scheme| rest.starts_with(scheme))?;
    let end = rest
        .find(|c: char| c == '<' || c.is_whitespace())
        .unwrap_or(rest.len());
    if end == scheme.len() {
        return None;
    }
    let url = rest[..end].trim_end_matches(['.', ',', '!', '?', ';', ':']);
    let link = Inline::Link {
        label: url.to_owned(),
        href: url.to_owned(),
    };
    Some((link, url.len()))
}

pub fn parse_inline(source: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let (mut from, mut at) = (0, 0);
    while let Some(next) = source[at..].chars().next() {
        let rest = &source[at..];
        let token = match next {
            '`' => code(rest),
            '[' => named_link(rest),
            '*' => strong(rest),
            'h' => bare_link(rest),
            _ => None,
        };
        let Some((token, length)) = token else {
            at += next.len_utf8();
            continue;
        };
        if from < at {
            out.push(Inline::Text(unescape(&source[from..at])));
        }
        out.push(token);
        at += length;
        from = at;
    }
    if from < source.len() {
        out.push(Inline::Text(unescape(&source[from..])));
    }
    out
}

/// The length of the opening backticks and the info text.
fn fence(line: &str) -> Option<(usize, &str)> {
    let info = line.trim_start_matches('`');
    let ticks = line.len() - info.len();
    (ticks >= 3 && !info.contains('`')).then_some((ticks, info))
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    let text = rest.trim_start();
    ((1..=4).contains(&level) && rest.len() > text.len() && !text.is_empty())
        .then_some((level, text))
}

fn project(line: &str) -> Option<&str> {
    line.strip_prefix("[[project]]").map(str::trim_start)
}

fn table_row(line: Option<&String>) -> bool {
    line.is_some_and(|l| l.len() >= 2 && l.starts_with('|') && l.ends_with('|'))
}

fn table_rule(line: Option<&String>) -> bool {
    line.is_some_and(|l| {
        l.len() >= 3
            && table_row(Some(l))
            && l.chars()
                .all(|c| matches!(c, '|' | ':' | '-') || c.is_whitespace())
    })
}

fn cells(line: &str) -> Vec<Vec<Inline>> {
    let parts: Vec<_> = line.split('|').collect();
    parts[1..parts.len() - 1]
        .iter()
        .map(|cell| parse_inline(cell.trim()))
        .collect()
}

/// Join soft wraps before parsing inlines, retaining explicit hard breaks.
fn paragraph_lines(raw: &[String]) -> Vec<Vec<Inline>> {
    let mut lines = Vec::new();
    let mut text = String::new();
    for line in raw {
        let hard = line.ends_with("  ") || line.ends_with('\\');
        let part = line.strip_suffix('\\').unwrap_or(line).trim();
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(part);
        if hard {
            lines.push(parse_inline(&text));
            text.clear();
        }
    }
    if !text.is_empty() {
        lines.push(parse_inline(&text));
    }
    lines
}

struct Item<'a> {
    indent: usize,
    ordered: bool,
    number: u32,
    text: &'a str,
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn list_item(line: Option<&String>) -> Option<Item<'_>> {
    let line = line?;
    let body = line.trim_start();
    let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (number, rest) = if digits > 0 {
        (
            body[..digits].parse().ok(),
            body[digits..].strip_prefix('.')?,
        )
    } else {
        (None, body.strip_prefix('-')?)
    };
    let text = rest.trim_start();
    (rest.len() > text.len()).then(|| Item {
        indent: indent(line),
        ordered: digits > 0,
        number: number.unwrap_or(1),
        text,
    })
}

struct Parser {
    lines: Vec<String>,
    at: usize,
}

impl Parser {
    fn line(&self, at: usize) -> Option<&String> {
        self.lines.get(at)
    }

    fn skip_blank(&self, from: usize) -> usize {
        (from..self.lines.len())
            .find(|at| !self.lines[*at].trim().is_empty())
            .unwrap_or(self.lines.len())
    }

    fn plain(&self, at: usize) -> bool {
        self.line(at).is_some_and(|line| {
            !line.trim().is_empty()
                && heading(line).is_none()
                && fence(line).is_none()
                && project(line).is_none()
                && list_item(Some(line)).is_none()
                && !(table_row(Some(line)) && table_rule(self.line(at + 1)))
        })
    }

    /// An indented line which is not a list item continues the item above it.
    fn continuation(&self, at: usize) -> bool {
        self.line(at).is_some_and(|line| {
            indent(line) > 0 && !line.trim().is_empty() && list_item(Some(line)).is_none()
        })
    }

    fn list(&mut self) -> Option<Block> {
        let first = list_item(self.line(self.at))?;
        let (level, ordered, start) = (first.indent, first.ordered, first.number);
        let same = |item: &Item<'_>| item.indent == level && item.ordered == ordered;
        let mut items = Vec::new();
        while self.at < self.lines.len() {
            let next = self.skip_blank(self.at);
            if list_item(self.line(next)).is_some_and(|item| same(&item)) {
                self.at = next;
            }
            let Some(item) = list_item(self.line(self.at)).filter(same) else {
                break;
            };
            let mut text = vec![item.text.to_owned()];
            self.at += 1;
            while self.plain(self.at) && indent(&self.lines[self.at]) > level {
                text.push(self.lines[self.at].trim().to_owned());
                self.at += 1;
            }
            let mut children = Vec::new();
            loop {
                if list_item(self.line(self.at)).is_some_and(|nested| nested.indent > level) {
                    children.extend(self.list());
                    continue;
                }
                let next = self.skip_blank(self.at);
                if next == self.at || !self.continuation(next) {
                    break;
                }
                self.at = next;
                while self.continuation(self.at) {
                    self.at += 1;
                }
                children.push(Block::Paragraph(paragraph_lines(
                    &self.lines[next..self.at],
                )));
            }
            items.push(ListItem {
                text: parse_inline(&text.join(" ")),
                children,
            });
        }
        Some(Block::List {
            ordered,
            start,
            items,
        })
    }

    fn block(&mut self) -> Option<Block> {
        let line = self.lines[self.at].clone();
        if line.trim().is_empty() {
            self.at += 1;
            return None;
        }
        if let Some((ticks, _)) = fence(&line) {
            let from = self.at + 1;
            let end = (from..self.lines.len())
                .find(|at| {
                    fence(self.lines[*at].trim_end())
                        .is_some_and(|(close, info)| info.is_empty() && close >= ticks)
                })
                .unwrap_or(self.lines.len());
            self.at = end + 1;
            return Some(Block::Code(self.lines[from..end].join("\n")));
        }
        if let Some((level, text)) = heading(&line) {
            self.at += 1;
            return Some(Block::Heading {
                level: level + 2,
                text: parse_inline(text),
            });
        }
        if let Some(note) = project(&line) {
            let mut note = vec![note.to_owned()];
            self.at += 1;
            while self.plain(self.at) {
                note.push(self.lines[self.at].trim().to_owned());
                self.at += 1;
            }
            return Some(Block::Project(note.join(" ").trim().to_owned()));
        }
        if table_row(Some(&line)) && table_rule(self.line(self.at + 1)) {
            self.at += 2;
            let mut rows = Vec::new();
            while table_row(self.line(self.at)) {
                rows.push(cells(&self.lines[self.at]));
                self.at += 1;
            }
            return Some(Block::Table {
                head: cells(&line),
                rows,
            });
        }
        if list_item(Some(&line)).is_some() {
            return self.list();
        }
        let from = self.at;
        while self.plain(self.at) {
            self.at += 1;
        }
        Some(Block::Paragraph(paragraph_lines(
            &self.lines[from..self.at],
        )))
    }
}

pub fn parse_markdown(source: &str) -> Vec<Block> {
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut parser = Parser {
        lines: source.split('\n').map(str::to_owned).collect(),
        at: 0,
    };
    let mut blocks = Vec::new();
    while parser.at < parser.lines.len() {
        blocks.extend(parser.block());
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Inline {
        Inline::Text(value.into())
    }

    fn link(label: &str, href: &str) -> Inline {
        Inline::Link {
            label: label.into(),
            href: href.into(),
        }
    }

    #[test]
    fn reads_inline_code_links_bold_and_bare_urls() {
        assert_eq!(
            parse_inline(
                "Откройте https://direct.yandex.ru/. **Важно** `x` [Справка](https://ya.ru/a\\&b) 1\\."
            ),
            [
                text("Откройте "),
                link("https://direct.yandex.ru/", "https://direct.yandex.ru/"),
                text(". "),
                Inline::Strong("Важно".into()),
                text(" "),
                Inline::Code("x".into()),
                text(" "),
                link("Справка", "https://ya.ru/a&b"),
                text(" 1."),
            ]
        );
        assert_eq!(parse_inline("a * b [c] ** `"), [text("a * b [c] ** `")]);
    }

    #[test]
    fn keeps_wrapped_prose_labels_and_project_notes_in_their_blocks() {
        let blocks = parse_markdown(
            "Проверьте **наличие\nкабинета**.\n\n1. Откройте\n   [Справку Яндекса](https://ya.ru).\n2. Сверьте данные.\n\n[[project]] Сверьте данные\nпроекта.",
        );
        let item = |text| ListItem {
            text,
            children: vec![],
        };
        assert_eq!(
            blocks,
            [
                Block::Paragraph(vec![vec![
                    text("Проверьте "),
                    Inline::Strong("наличие кабинета".into()),
                    text("."),
                ]]),
                Block::List {
                    ordered: true,
                    start: 1,
                    items: vec![
                        item(vec![
                            text("Откройте "),
                            link("Справку Яндекса", "https://ya.ru"),
                            text("."),
                        ]),
                        item(vec![text("Сверьте данные.")]),
                    ],
                },
                Block::Project("Сверьте данные проекта.".into()),
            ]
        );
    }

    #[test]
    fn preserves_line_breaks_and_indentation_in_fenced_examples() {
        let sample = "  <a href=\"https://ya.ru\">Example</a>\n\n  x";
        let blocks = parse_markdown(&format!("Пример:\n```html\n{sample}\n```\nДальше."));
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[1], Block::Code(sample.into()));
    }

    #[test]
    fn builds_headings_lists_tables_paragraphs_and_the_project_box() {
        let blocks = parse_markdown(
            "# 1.1. Кабинет\n\nПервая строка  \nвторая\n\n1. Шаг\n   - вложенный\n\n   продолжение\n\n2. Шаг два\n\n[[project]] Сверьте данные.\n\n| Проверка | Результат |\n|---|---|\n| Кабинет | Существует |",
        );
        assert_eq!(blocks.len(), 5);
        assert!(matches!(blocks[0], Block::Heading { level: 3, .. }));
        assert_eq!(
            blocks[1],
            Block::Paragraph(vec![vec![text("Первая строка")], vec![text("вторая")]])
        );
        let Block::List { items, .. } = &blocks[2] else {
            panic!("list");
        };
        assert_eq!(items.len(), 2);
        // An indented paragraph continues the innermost item, as on live.
        let Block::List { items: nested, .. } = &items[0].children[0] else {
            panic!("nested list");
        };
        assert_eq!(
            nested[0].children,
            [Block::Paragraph(vec![vec![text("продолжение")]])]
        );
        assert_eq!(blocks[3], Block::Project("Сверьте данные.".into()));
        assert!(
            matches!(&blocks[4], Block::Table { head, rows } if head.len() == 2 && rows.len() == 1)
        );
    }
}
