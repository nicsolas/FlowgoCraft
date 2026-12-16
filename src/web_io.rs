//! Browser I/O helpers for WebAssembly (`wasm32-unknown-unknown`):
//! - `localStorage` persistence for settings, language, and autosave
//! - Blob-based file downloads (`.fprg`, `.svg`, `.html`, `.csv`, `.fctest.json`)
//! - Hidden `<input type="file">` uploads delivered via a shared queue
//! - Document title, URL query parameters, and loading overlay helpers

use crate::settings::UiLang;
use eframe::egui;
use std::cell::RefCell;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

/// Kind of file upload initiated by the user in the browser UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadKind {
    Program,
    Cpp,
    Python,
    TestSuite,
    ClassGradeFiles,
    ColorSchemes,
}

/// Raw file payload returned by a browser `<input type="file">` picker.
#[derive(Clone, Debug)]
pub struct UploadedFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Completed batch of one or more uploaded files ready for `FlowApp::update`.
#[derive(Clone, Debug)]
pub struct UploadBatch {
    pub kind: UploadKind,
    pub files: Vec<UploadedFile>,
}

thread_local! {
    static PENDING_UPLOADS: RefCell<Vec<UploadBatch>> = const { RefCell::new(Vec::new()) };
}

fn push_upload_batch(batch: UploadBatch) {
    PENDING_UPLOADS.with(|q| q.borrow_mut().push(batch));
}

/// Drains all completed browser file uploads queued since the last frame.
pub fn take_pending_uploads() -> Vec<UploadBatch> {
    PENDING_UPLOADS.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn storage_get(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok()?
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(key, value);
    }
}

pub fn storage_remove(key: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(key);
    }
}

pub fn set_document_title(title: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        doc.set_title(title);
    }
}

/// Reads `?exam=...` and `?lang=...` from `window.location.search`.
pub fn parse_url_params() -> (bool, Option<UiLang>) {
    let search = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default();
    crate::parse_url_query(&search)
}

/// Reads the current URL fragment (`window.location.hash`), e.g. `#share=...`.
pub fn location_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

pub fn hide_loading_overlay() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id("loading_overlay") {
            el.remove();
        }
    }
}

pub fn show_loading_error(message: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id("loading_status") {
            el.set_text_content(Some(message));
        }
    }
}

/// Triggers a browser file download using a temporary `Blob` URL and `<a download>`.
pub fn download_text_file(filename: &str, mime: &str, content: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "Browser window unavailable".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "Browser document unavailable".to_string())?;

    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(content));

    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type(mime);

    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag)
        .map_err(|e| format!("Failed to create Blob: {e:?}"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|e| format!("Failed to create object URL: {e:?}"))?;

    let anchor_el = document
        .create_element("a")
        .map_err(|e| format!("Failed to create <a> element: {e:?}"))?;
    let anchor: web_sys::HtmlAnchorElement = anchor_el
        .dyn_into()
        .map_err(|_| "Created element is not an HtmlAnchorElement".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    let _ = anchor.set_attribute("style", "display:none");

    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
    }
    anchor.click();
    anchor.remove();

    let revoke_cb = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        revoke_cb.as_ref().unchecked_ref(),
        2000,
    );
    Ok(())
}

/// Opens the native browser file picker via a temporary hidden `<input type="file">`.
/// Selected file bytes are pushed to `PENDING_UPLOADS` and trigger an `egui` repaint.
pub fn trigger_file_upload(kind: UploadKind, accept: &str, multiple: bool, ctx: egui::Context) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(el) = document.create_element("input") else {
        return;
    };
    let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() else {
        return;
    };
    input.set_type("file");
    if !accept.is_empty() {
        input.set_accept(accept);
    }
    input.set_multiple(multiple);
    let _ = input.set_attribute("style", "display:none");

    if let Some(body) = document.body() {
        let _ = body.append_child(&input);
    }

    let input_for_cb = input.clone();
    let onchange = Closure::once_into_js(move |_event: web_sys::Event| {
        let mut selected: Vec<web_sys::File> = Vec::new();
        if let Some(file_list) = input_for_cb.files() {
            for idx in 0..file_list.length() {
                if let Some(file) = file_list.get(idx) {
                    selected.push(file);
                }
            }
        }
        input_for_cb.remove();

        if selected.is_empty() {
            return;
        }

        wasm_bindgen_futures::spawn_local(async move {
            let mut uploaded = Vec::with_capacity(selected.len());
            for file in selected {
                let name = file.name();
                if let Ok(buf) = JsFuture::from(file.array_buffer()).await {
                    let bytes = js_sys::Uint8Array::new(&buf).to_vec();
                    uploaded.push(UploadedFile { name, bytes });
                }
            }
            if !uploaded.is_empty() {
                push_upload_batch(UploadBatch {
                    kind,
                    files: uploaded,
                });
                ctx.request_repaint();
            }
        });
    });

    input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
    input.click();
}
