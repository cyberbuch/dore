//! Сваляне на байтове като файл в браузъра (само web изграждане).

/// Сваля `data` като файл `name` през Blob/URL (клиентска страна).
pub fn download_bytes(name: &str, data: &[u8]) {
    #[cfg(not(feature = "web"))]
    {
        let _ = (name, data);
    }
    #[cfg(feature = "web")]
    {
        use wasm_bindgen::JsCast;
        let arr = js_sys::Uint8Array::from(data);
        let parts = js_sys::Array::new();
        parts.push(&arr);
        let blob = match web_sys::Blob::new_with_u8_array_sequence(&parts) {
            Ok(b) => b,
            Err(_) => return,
        };
        let url = match web_sys::Url::create_object_url_with_blob(&blob) {
            Ok(u) => u,
            Err(_) => return,
        };
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Ok(a) = doc
                .create_element("a")
                .unwrap()
                .dyn_into::<web_sys::HtmlAnchorElement>()
            {
                a.set_href(&url);
                a.set_download(name);
                a.click();
            }
        }
        let _ = web_sys::Url::revoke_object_url(&url);
    }
}
