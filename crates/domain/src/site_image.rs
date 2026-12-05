//! Images uploaded to «Структура сайта — аудит» (legacy `guruHubImageFromFileV502`: the browser scales the file to
//! at most 1200 px and sends WebP). docs/domain/01-gates-0-2.md «Image upload».

/// Largest stored image (the request body limit is 1 MiB).
pub const MAX_BYTES: usize = 900 * 1024;
/// Longest kept file name.
pub const MAX_NAME: usize = 200;

/// The image type from its first bytes: PNG, JPEG, WebP or GIF (legacy accepts these four).
pub fn kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// The shown file name: the last path part, trimmed, at most [`MAX_NAME`] characters.
pub fn file_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("").trim();
    base.chars()
        .take(MAX_NAME)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The value stored in the image field: the image's API path, the file name after `#` (shown under the preview,
/// legacy `imageName`).
pub fn field_value(project: &str, image: &str, name: &str) -> String {
    let path = format!("/api/projects/{project}/site-images/{image}");
    if name.is_empty() {
        path
    } else {
        format!("{path}#{}", encode(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Image upload»: type, name and the stored value.
    #[test]
    fn site_image_upload() {
        assert_eq!(kind(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(kind(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(kind(b"GIF89a.."), Some("image/gif"));
        assert_eq!(kind(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(kind(b"<svg"), None);
        assert_eq!(file_name(" C:\\fakepath\\Фото 1.png "), "Фото 1.png");
        assert_eq!(file_name(&"a".repeat(300)).len(), MAX_NAME);
        assert_eq!(
            field_value("p", "i", "Фото 1.png"),
            "/api/projects/p/site-images/i#%D0%A4%D0%BE%D1%82%D0%BE%201.png"
        );
        assert_eq!(field_value("p", "i", ""), "/api/projects/p/site-images/i");
    }
}
