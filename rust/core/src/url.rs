//! Public URL extraction: Filen's established URL form and Proton's JSON
//! `urlAccess.url`, ported from the Python `core.py`.

use std::sync::OnceLock;

use regex::Regex;
use url::Url;

use crate::{normalize_provider, Result, PROVIDER_PROTON};

static ANSI_RE: OnceLock<Regex> = OnceLock::new();
static FILEN_URL_RE: OnceLock<Regex> = OnceLock::new();

fn ansi_re() -> &'static Regex {
    ANSI_RE.get_or_init(|| Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").expect("valid ANSI regex"))
}

fn filen_url_re() -> &'static Regex {
    FILEN_URL_RE.get_or_init(|| {
        Regex::new(r#"https://app\.filen\.io/#/[^\s<>"']+"#).expect("valid Filen URL regex")
    })
}

/// Strip ANSI color sequences from CLI output.
pub fn clean_output(value: &str) -> String {
    ansi_re().replace_all(value, "").into_owned()
}

/// Extract the public URL from CLI output for the given provider.
pub fn extract_public_url(output: &str, provider: &str) -> Result<Option<String>> {
    let provider = normalize_provider(provider)?;
    if provider == PROVIDER_PROTON {
        return Ok(extract_proton_public_url(output));
    }
    let cleaned = clean_output(output);
    Ok(filen_url_re()
        .find(&cleaned)
        .map(|m| m.as_str().trim_end_matches(&['.', ',', ';'][..]).to_string()))
}

/// Yield JSON values, tolerating non-JSON lines around CLI output (the Python
/// whole-text parse plus raw-decode scan at each `{`).
fn json_objects(output: &str) -> Vec<serde_json::Value> {
    let cleaned = clean_output(output);
    let text = cleaned.trim();
    if text.is_empty() {
        return Vec::new();
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        return vec![value];
    }
    let mut objects = Vec::new();
    for (index, character) in text.char_indices() {
        if character != '{' {
            continue;
        }
        let mut stream =
            serde_json::Deserializer::from_str(&text[index..]).into_iter::<serde_json::Value>();
        if let Some(Ok(value)) = stream.next() {
            objects.push(value);
        }
    }
    objects
}

fn proton_url_from_value(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Array(items) => items.iter().find_map(proton_url_from_value),
        serde_json::Value::Object(map) => {
            if let Some(access) = map.get("urlAccess").and_then(|a| a.as_object()) {
                if let Some(candidate) = access.get("url").and_then(|u| u.as_str()) {
                    let candidate = candidate.trim();
                    if let Ok(parsed) = Url::parse(candidate) {
                        let valid = parsed.scheme() == "https"
                            && parsed.host_str() == Some("drive.proton.me")
                            && parsed.path().starts_with("/urls/")
                            && parsed.username().is_empty()
                            && parsed.password().is_none();
                        if valid {
                            return Some(candidate.to_string());
                        }
                    }
                }
            }
            map.values().find_map(|nested| {
                if nested.is_object() || nested.is_array() {
                    proton_url_from_value(nested)
                } else {
                    None
                }
            })
        }
        _ => None,
    }
}

fn extract_proton_public_url(output: &str) -> Option<String> {
    json_objects(output).iter().find_map(proton_url_from_value)
}
