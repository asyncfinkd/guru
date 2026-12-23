//! Texts of the export result panel (React `features/gates/export-format.ts`).

/// JavaScript `toFixed(1)` with a comma. Exact ties round up, unlike Rust's
/// formatter; with one decimal only quarters can be exact ties.
fn one_decimal(value: f64) -> String {
    let value = if (value * 4.0).fract() == 0.0 {
        (value * 10.0 + 0.5).floor() / 10.0
    } else {
        value
    };
    format!("{value:.1}").replace('.', ",")
}

/// The unit key under `gates.export` and its number: megabytes with one decimal,
/// whole kilobytes, else bytes.
pub fn file_size(bytes: usize) -> (&'static str, String) {
    const KB: usize = 1024;
    const MB: usize = KB * KB;
    if bytes >= MB {
        ("megabytes", one_decimal(bytes as f64 / MB as f64))
    } else if bytes >= KB {
        ("kilobytes", ((bytes + KB / 2) / KB).to_string())
    } else {
        ("bytes", bytes.to_string())
    }
}

/// Seconds with one decimal and a comma, as «Время: 0,4 с.».
pub fn seconds(ms: f64) -> String {
    one_decimal(ms / 1000.0)
}

/// The file name from `Content-Disposition: attachment; filename="…"`.
pub fn attachment_name(disposition: Option<&str>, fallback: &str) -> String {
    disposition
        .and_then(|value| {
            // The first `filename="` followed by a non-empty quoted name.
            value.match_indices("filename=\"").find_map(|(at, prefix)| {
                let rest = &value[at + prefix.len()..];
                rest.find('"')
                    .filter(|end| *end > 0)
                    .map(|end| &rest[..end])
            })
        })
        .unwrap_or(fallback)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_the_file_size_as_react() {
        assert_eq!(file_size(512), ("bytes", "512".into()));
        assert_eq!(file_size(1024), ("kilobytes", "1".into()));
        assert_eq!(file_size(1536), ("kilobytes", "2".into()));
        assert_eq!(file_size(1024 * 1024 - 1), ("kilobytes", "1024".into()));
        assert_eq!(file_size(1024 * 1024 * 5 / 4), ("megabytes", "1,3".into()));
    }

    #[test]
    fn formats_seconds_with_a_comma() {
        assert_eq!(seconds(412.0), "0,4");
        assert_eq!(seconds(2080.0), "2,1");
        // JavaScript: (0.25).toFixed(1) === '0.3', (0.35).toFixed(1) === '0.3'.
        assert_eq!(seconds(250.0), "0,3");
        assert_eq!(seconds(350.0), "0,3");
    }

    #[test]
    fn reads_the_file_name_of_the_attachment() {
        assert_eq!(
            attachment_name(
                Some("attachment; filename=\"guru-project-test-all.json\""),
                "x.json"
            ),
            "guru-project-test-all.json"
        );
        assert_eq!(attachment_name(None, "x.json"), "x.json");
        assert_eq!(attachment_name(Some("attachment"), "x.json"), "x.json");
        assert_eq!(attachment_name(Some("filename=\"\""), "x.json"), "x.json");
    }
}
