//! Code generators for mcpgen.

#![forbid(unsafe_code)]

use mcpgen_core::Manifest;

pub mod rust;

/// A single generated file in the output project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: String,
    pub contents: String,
}

/// What we know how to generate.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Language {
    Rust,
}

pub fn generate(language: Language, manifest: &Manifest) -> Vec<GeneratedFile> {
    match language {
        Language::Rust => rust::generate(manifest),
    }
}
