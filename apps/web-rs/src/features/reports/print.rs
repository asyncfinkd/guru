//! The printable page of «PDF» and the files of «CSV». Port of `print.ts`.

fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn cells(tag: &str, values: &[String]) -> String {
    values
        .iter()
        .map(|value| format!("<{tag}>{}</{tag}>", escape(value)))
        .collect()
}

/// A printable page: a heading and one table.
pub fn printable_table(
    title: &str,
    heading: &str,
    columns: &[String],
    rows: &[Vec<String>],
) -> String {
    const STYLE: &str = "body{font-family:Arial,sans-serif;padding:24px;color:#111}h1{font-size:24px}\
        table{width:100%;border-collapse:collapse;font-size:11px}\
        th,td{border:1px solid #ddd;padding:8px;text-align:left;vertical-align:top}th{background:#f3f3f3}";
    let body: String = rows
        .iter()
        .map(|row| format!("<tr>{}</tr>", cells("td", row)))
        .collect();
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>{STYLE}</style></head>\
         <body><h1>{}</h1><table><thead><tr>{}</tr></thead><tbody>{body}</tbody></table></body></html>",
        escape(title),
        escape(heading),
        cells("th", columns),
    )
}

#[cfg(target_arch = "wasm32")]
pub use browser::{open_printable, save_file};

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::time::Duration;

    use guru_api_client::FileResponse;
    use leptos::prelude::set_timeout;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    fn blob_url(bytes: &[u8], mime: &str) -> Result<String, JsValue> {
        let options = web_sys::BlobPropertyBag::new();
        options.set_type(mime);
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
        web_sys::Url::create_object_url_with_blob(&blob)
    }

    /// Opens the page in a new window and prints it; `false` when the browser
    /// blocked the window.
    pub fn open_printable(html: &str) -> bool {
        let Ok(url) = blob_url(html.as_bytes(), "text/html;charset=utf-8") else {
            return false;
        };
        let opened = web_sys::window()
            .and_then(|window| window.open_with_url_and_target(&url, "_blank").ok())
            .flatten();
        let Some(opened) = opened else {
            let _ = web_sys::Url::revoke_object_url(&url);
            return false;
        };
        let page = opened.clone();
        let print = Closure::once_into_js(move || {
            set_timeout(
                move || {
                    let _ = page.print();
                },
                Duration::from_millis(250),
            );
        });
        let _ = opened.add_event_listener_with_callback("load", print.unchecked_ref());
        set_timeout(
            move || {
                let _ = web_sys::Url::revoke_object_url(&url);
            },
            Duration::from_secs(60),
        );
        true
    }

    /// Saves the server's file under a name.
    pub fn save_file(file: &FileResponse, name: &str) {
        let _ = try_save(file, name);
    }

    fn try_save(file: &FileResponse, name: &str) -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or(JsValue::NULL)?;
        let url = blob_url(
            &file.bytes,
            file.content_type.as_deref().unwrap_or_default(),
        )?;
        let anchor = document
            .create_element("a")?
            .unchecked_into::<web_sys::HtmlAnchorElement>();
        anchor.set_href(&url);
        anchor.set_download(name);
        let body = document.body().ok_or(JsValue::NULL)?;
        body.append_child(&anchor)?;
        anchor.click();
        anchor.remove();
        web_sys::Url::revoke_object_url(&url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_printed_table_escapes_its_text() {
        let page = printable_table(
            "6. <Отчёты>",
            "«A» & 'B'",
            &["Название".into()],
            &[vec!["\"x\"".into()]],
        );
        assert!(page.starts_with(
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>6. &lt;Отчёты&gt;</title><style>body{"
        ));
        assert!(page.ends_with(
            "th{background:#f3f3f3}</style></head><body><h1>«A» &amp; &#39;B&#39;</h1><table><thead><tr>\
             <th>Название</th></tr></thead><tbody><tr><td>&quot;x&quot;</td></tr></tbody></table></body></html>"
        ));
    }
}
