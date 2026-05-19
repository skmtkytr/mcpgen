//! WASM bindings for mcpgen.
//!
//! Two entry points are exposed to JS:
//!
//! - `validate_yaml(yaml)` — parse and validate a manifest, returning either
//!   the parsed object (so the UI can render a normalised view) or a list of
//!   error strings.
//! - `generate(language, yaml)` — produce the file list for the requested
//!   target language.

#![forbid(unsafe_code)]

use mcpgen_core::Manifest;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn _start() {
    #[cfg(feature = "console-panic")]
    console_error_panic_hook::set_once();
}

#[derive(Serialize)]
struct ValidationResult {
    ok: bool,
    errors: Vec<String>,
    manifest: Option<Manifest>,
}

#[wasm_bindgen]
pub fn validate_yaml(yaml: &str) -> Result<JsValue, JsError> {
    let result = match Manifest::from_yaml(yaml) {
        Err(e) => ValidationResult {
            ok: false,
            errors: vec![e.to_string()],
            manifest: None,
        },
        Ok(m) => match m.validate() {
            Ok(()) => ValidationResult {
                ok: true,
                errors: vec![],
                manifest: Some(m),
            },
            Err(errs) => ValidationResult {
                ok: false,
                errors: errs.into_iter().map(|e| e.to_string()).collect(),
                manifest: Some(m),
            },
        },
    };
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsError::new(&e.to_string()))
}

#[derive(Serialize)]
struct GeneratedFileJs {
    path: String,
    contents: String,
}

#[derive(Serialize)]
struct GenerateResult {
    ok: bool,
    errors: Vec<String>,
    files: Vec<GeneratedFileJs>,
}

#[wasm_bindgen]
pub fn generate(language: &str, yaml: &str) -> Result<JsValue, JsError> {
    let manifest = match Manifest::from_yaml(yaml) {
        Ok(m) => m,
        Err(e) => {
            let r = GenerateResult {
                ok: false,
                errors: vec![e.to_string()],
                files: vec![],
            };
            return serde_wasm_bindgen::to_value(&r).map_err(|e| JsError::new(&e.to_string()));
        }
    };
    if let Err(errs) = manifest.validate() {
        let r = GenerateResult {
            ok: false,
            errors: errs.into_iter().map(|e| e.to_string()).collect(),
            files: vec![],
        };
        return serde_wasm_bindgen::to_value(&r).map_err(|e| JsError::new(&e.to_string()));
    }
    let lang = match language {
        "rust" => mcpgen_gen::Language::Rust,
        other => {
            return Err(JsError::new(&format!(
                "unsupported language '{other}' (P1 supports: rust)"
            )))
        }
    };
    let files = mcpgen_gen::generate(lang, &manifest);
    let r = GenerateResult {
        ok: true,
        errors: vec![],
        files: files
            .into_iter()
            .map(|f| GeneratedFileJs {
                path: f.path,
                contents: f.contents,
            })
            .collect(),
    };
    serde_wasm_bindgen::to_value(&r).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
pub fn supported_languages() -> Vec<String> {
    vec!["rust".into()]
}
