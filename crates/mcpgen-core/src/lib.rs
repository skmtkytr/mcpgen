//! Manifest types and validation for mcpgen.
//!
//! A [`Manifest`] is the single source of truth that all language generators
//! consume. YAML or JSON serialised into this struct round-trips losslessly.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Manifest {
    /// Server package name (must be a valid identifier in Rust/TS/Python/Go).
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub transport: Transport,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Tool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Resource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prompts: Vec<Prompt>,
}

fn default_version() -> String {
    "0.1.0".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    #[default]
    Stdio,
    Http,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tool {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// JSON Schema describing the tool's input. Stored verbatim so generators
    /// can render language-specific argument types from it.
    #[serde(default = "empty_object_schema")]
    pub input: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Resource {
    pub uri_template: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Prompt {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<PromptArgument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PromptArgument {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
}

fn empty_object_schema() -> serde_json::Value {
    serde_json::json!({ "type": "object" })
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("YAML parse error: {0}")]
    Yaml(String),
    #[error("JSON parse error: {0}")]
    Json(String),
}

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("manifest name is empty")]
    EmptyName,
    #[error("manifest name '{0}' is not a valid identifier (use [A-Za-z_][A-Za-z0-9_-]*)")]
    InvalidName(String),
    #[error("duplicate tool name: '{0}'")]
    DuplicateToolName(String),
    #[error("duplicate prompt name: '{0}'")]
    DuplicatePromptName(String),
    #[error("tool '{0}' has empty name")]
    EmptyToolName(String),
    #[error("tool '{0}' input must be a JSON Schema object (got {1})")]
    BadInputSchema(String, &'static str),
}

impl Manifest {
    pub fn from_yaml(src: &str) -> Result<Self, ParseError> {
        serde_yml::from_str(src).map_err(|e| ParseError::Yaml(e.to_string()))
    }

    pub fn to_yaml(&self) -> String {
        serde_yml::to_string(self).expect("Manifest serialises to YAML")
    }

    pub fn from_json(src: &str) -> Result<Self, ParseError> {
        serde_json::from_str(src).map_err(|e| ParseError::Json(e.to_string()))
    }

    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if self.name.is_empty() {
            errors.push(ValidationError::EmptyName);
        } else if !is_valid_package_name(&self.name) {
            errors.push(ValidationError::InvalidName(self.name.clone()));
        }
        let mut tool_names = std::collections::HashSet::new();
        for t in &self.tools {
            if t.name.is_empty() {
                errors.push(ValidationError::EmptyToolName(t.name.clone()));
            } else if !tool_names.insert(t.name.clone()) {
                errors.push(ValidationError::DuplicateToolName(t.name.clone()));
            }
            match &t.input {
                serde_json::Value::Object(_) => {}
                v => errors.push(ValidationError::BadInputSchema(
                    t.name.clone(),
                    json_value_kind(v),
                )),
            }
        }
        let mut prompt_names = std::collections::HashSet::new();
        for p in &self.prompts {
            if !prompt_names.insert(p.name.clone()) {
                errors.push(ValidationError::DuplicatePromptName(p.name.clone()));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

fn is_valid_package_name(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn json_value_kind(v: &serde_json::Value) -> &'static str {
    match v {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Manifest {
        Manifest {
            name: "weather-server".into(),
            version: "0.1.0".into(),
            description: Some("Demo".into()),
            transport: Transport::Stdio,
            tools: vec![Tool {
                name: "get_weather".into(),
                description: Some("Get the weather of a city".into()),
                input: serde_json::json!({
                    "type": "object",
                    "required": ["city"],
                    "properties": {
                        "city": { "type": "string" },
                        "date": { "type": "string" }
                    }
                }),
                output: None,
            }],
            resources: vec![],
            prompts: vec![],
        }
    }

    #[test]
    fn yaml_roundtrip() {
        let m = sample();
        let yaml = m.to_yaml();
        let back = Manifest::from_yaml(&yaml).unwrap();
        assert_eq!(m, back);
    }

    #[test]
    fn minimal_yaml_parses() {
        let yaml = "name: foo\n";
        let m = Manifest::from_yaml(yaml).unwrap();
        assert_eq!(m.name, "foo");
        assert_eq!(m.version, "0.1.0");
        assert_eq!(m.transport, Transport::Stdio);
        assert!(m.tools.is_empty());
    }

    #[test]
    fn validate_ok() {
        assert!(sample().validate().is_ok());
    }

    #[test]
    fn validate_rejects_empty_name() {
        let mut m = sample();
        m.name = "".into();
        let errs = m.validate().unwrap_err();
        assert!(matches!(errs[0], ValidationError::EmptyName));
    }

    #[test]
    fn validate_rejects_duplicate_tool() {
        let mut m = sample();
        m.tools.push(m.tools[0].clone());
        let errs = m.validate().unwrap_err();
        assert!(matches!(errs[0], ValidationError::DuplicateToolName(_)));
    }

    #[test]
    fn validate_rejects_invalid_input_schema() {
        let mut m = sample();
        m.tools[0].input = serde_json::json!("not an object");
        let errs = m.validate().unwrap_err();
        assert!(matches!(errs[0], ValidationError::BadInputSchema(_, _)));
    }
}
