use serde::Serialize;
use crate::environment::{self, ToolId};
use std::{fs, path::{Path, PathBuf}};
use quick_xml::{events::Event, Reader};

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FINDINGS: usize = 32;
const SOURCES: &[&str] = &[
    "package.json", ".nvmrc", ".node-version", "composer.json",
    "Cargo.toml", "rust-toolchain.toml", "pom.xml",
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirementFinding {
    pub ecosystem: String,
    pub source_file: String,
    pub field: String,
    pub raw_value: Option<String>,
    pub interpretation: String,
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirementsSnapshot {
    pub selected_folder: String,
    pub inspected_at: u64,
    pub state: String,
    pub findings: Vec<RequirementFinding>,
    pub warnings: Vec<String>,
}

fn finding(ecosystem: &str, file: &str, field: &str, raw: Option<String>, interpretation: &str, status: &str, reason: Option<&str>) -> RequirementFinding {
    RequirementFinding {
        ecosystem: ecosystem.into(), source_file: file.into(), field: field.into(),
        raw_value: raw, interpretation: interpretation.into(), status: status.into(),
        reason: reason.map(str::to_string),
    }
}

fn bounded_read(path: &Path, remaining: &mut u64) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.file_type().is_file() { return Err("Source is not a regular file.".into()); }
    if metadata.file_type().is_symlink() { return Err("Symbolic-link metadata sources are not followed.".into()); }
    if metadata.len() > MAX_FILE_BYTES { return Err("Metadata file exceeds the 1 MiB limit.".into()); }
    if metadata.len() > *remaining { return Err("Total metadata inspection limit of 4 MiB reached.".into()); }
    *remaining -= metadata.len();
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|_| "Metadata is not valid UTF-8.".into())
}

fn json_string(value: &serde_json::Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

fn static_constraint(raw: &str, ecosystem: &str) -> (String, String, Option<String>) {
    let value = raw.trim();
    if value.is_empty() { return ("Unknown".into(), "unknown".into(), Some("Constraint is empty.".into())); }
    let unsupported = value.contains('*') || value.contains("||") || value.contains(" - ")
        || value.contains("workspace:") || value.contains("file:") || value.contains("http:")
        || value.contains("dev-") || value.contains("x") || value.contains("X");
    if unsupported {
        return ("Unsupported constraint syntax".into(), "unknown".into(), Some("Constraint is outside the conservative v1 parser subset.".into()));
    }
    let normalized = value.trim_start_matches(['^', '~', '=', '>', '<', ' ']).trim();
    let version = normalized.split(',').next().unwrap_or(normalized).trim();
    if semver::Version::parse(version).is_ok() {
        return (format!("Version constraint: {value}"), "unknown".into(), Some(format!("{ecosystem} constraint requires comparison against detected versions during integration.")));
    }
    ("Unresolved requirement".into(), "unknown".into(), Some("Value is not a supported explicit semantic version.".into()))
}

fn push_limited(findings: &mut Vec<RequirementFinding>, item: RequirementFinding, warnings: &mut Vec<String>) {
    if findings.len() < MAX_FINDINGS { findings.push(item); }
    else if !warnings.iter().any(|warning| warning.contains("32 findings")) {
        warnings.push("Maximum of 32 findings reached; additional declarations were omitted.".into());
    }
}

fn parse_node_json(text: &str, findings: &mut Vec<RequirementFinding>, warnings: &mut Vec<String>) {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => { push_limited(findings, finding("node", "package.json", "engines.node", None, "Malformed JSON", "unknown", Some("package.json could not be parsed as JSON.")), warnings); return; }
    };
    if let Some(raw) = value.pointer("/engines/node").and_then(json_string) {
        let (interpretation, status, reason) = static_constraint(&raw, "Node.js");
        push_limited(findings, finding("node", "package.json", "engines.node", Some(raw), &interpretation, &status, reason.as_deref()), warnings);
    }
}

fn parse_composer(text: &str, findings: &mut Vec<RequirementFinding>, warnings: &mut Vec<String>) {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => { push_limited(findings, finding("php", "composer.json", "require.php", None, "Malformed JSON", "unknown", Some("composer.json could not be parsed as JSON.")), warnings); return; }
    };
    if let Some(raw) = value.pointer("/require/php").and_then(json_string) {
        let (interpretation, status, reason) = static_constraint(&raw, "Composer");
        push_limited(findings, finding("php", "composer.json", "require.php", Some(raw), &interpretation, &status, reason.as_deref()), warnings);
    }
    if let Some(raw) = value.pointer("/config/platform/php").and_then(json_string) {
        push_limited(findings, finding("php", "composer.json", "config.platform.php", Some(raw.clone()), &format!("Simulated Composer platform PHP version: {raw}"), "unknown", Some("Platform simulation is informational and is not the required PHP runtime.")), warnings);
    }
}

fn parse_toml(text: &str, file: &str, findings: &mut Vec<RequirementFinding>, warnings: &mut Vec<String>) {
    let value: toml::Value = match toml::from_str(text) {
        Ok(value) => value,
        Err(_) => { push_limited(findings, finding("rust", file, "package.rust-version/toolchain.channel", None, "Malformed TOML", "unknown", Some("Metadata could not be parsed as TOML.")), warnings); return; }
    };
    if file == "Cargo.toml" {
        if let Some(raw) = value.get("package").and_then(|v| v.get("rust-version")).and_then(toml::Value::as_str) {
            let status = if semver::Version::parse(raw).is_ok() { "unknown" } else { "unknown" };
            push_limited(findings, finding("rust", file, "package.rust-version", Some(raw.into()), &format!("Declared Rust MSRV: {raw}"), status, Some("Local capability comparison is deferred to the integrated inspector.")), warnings);
        }
    } else if let Some(raw) = value.get("toolchain").and_then(|v| v.get("channel")).and_then(toml::Value::as_str) {
        let explicit = semver::Version::parse(raw).is_ok() || matches!(raw, "stable" | "beta" | "nightly");
        push_limited(findings, finding("rust", file, "toolchain.channel", Some(raw.into()), if explicit { "Explicit Rust toolchain channel" } else { "Unresolved Rust toolchain channel" }, "unknown", if explicit { Some("Channel is identified but not compared with local installations yet.") } else { Some("Floating or unsupported channel syntax is not resolved.") }), warnings);
    }
}

fn parse_pom(text: &str, findings: &mut Vec<RequirementFinding>, warnings: &mut Vec<String>) {
    if text.contains("<!DOCTYPE") || text.contains("<!ENTITY") || text.contains("<!doctype") || text.contains("<!entity") {
        push_limited(findings, finding("java", "pom.xml", "maven.compiler.*", None, "Unsafe XML declaration rejected", "unknown", Some("DTD and entity declarations are not accepted.")), warnings);
        return;
    }
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<String> = Vec::new();
    let mut properties = std::collections::BTreeMap::<String, String>::new();
    let mut compiler = std::collections::BTreeMap::<String, String>::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => stack.push(String::from_utf8_lossy(event.name().as_ref()).to_string()),
            Ok(Event::Text(event)) => {
                let value = event.decode().unwrap_or_default().trim().to_string();
                if value.is_empty() { continue; }
                if stack.len() >= 2 && stack[stack.len()-2] == "properties" {
                    properties.insert(stack.last().cloned().unwrap_or_default(), value.clone());
                }
                if stack.len() >= 2 && stack[stack.len()-2] == "maven.compiler" {
                    compiler.insert(stack.last().cloned().unwrap_or_default(), value);
                }
                if stack.len() >= 3 && stack[stack.len()-3] == "project" && stack[stack.len()-2] == "properties" {
                    properties.insert(stack.last().cloned().unwrap_or_default(), value);
                }
            }
            Ok(Event::End(_)) => { stack.pop(); }
            Ok(Event::DocType(_)) => {
                push_limited(findings, finding("java", "pom.xml", "XML", None, "DTD rejected", "unknown", Some("DTD declarations are disabled.")), warnings);
                return;
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                push_limited(findings, finding("java", "pom.xml", "XML", None, "Malformed XML", "unknown", Some("pom.xml could not be parsed safely.")), warnings);
                return;
            }
            _ => {}
        }
    }
    for key in ["release", "source", "target"] {
        if let Some(raw) = compiler.get(key) {
            let resolved = if raw.starts_with("${") && raw.ends_with('}') {
                properties.get(&raw[2..raw.len()-1]).cloned()
            } else if raw.contains("${") { None } else { Some(raw.clone()) };
            let (interpretation, status, reason) = match resolved {
                Some(value) => (format!("Java compiler {key}: {value}"), "unknown", Some("Static value extracted; local Java compatibility comparison is pending.".to_string())),
                None => ("Unresolved Maven property expression".into(), "unknown", Some("Only static literal and resolvable property values are supported.".into())),
            };
            push_limited(findings, finding("java", "pom.xml", &format!("maven.compiler.{key}"), Some(raw.clone()), &interpretation, status, reason.as_deref()), warnings);
        }
    }
}

fn inspect_file(root: &Path, name: &str, remaining: &mut u64, findings: &mut Vec<RequirementFinding>, warnings: &mut Vec<String>) {
    let path = root.join(name);
    if !path.exists() { return; }
    let text = match bounded_read(&path, remaining) {
        Ok(text) => text,
        Err(reason) => {
            let ecosystem = if name.contains("php") || name == "composer.json" { "php" } else if name.contains("rust") || name == "Cargo.toml" { "rust" } else if name == "pom.xml" { "java" } else { "node" };
            push_limited(findings, finding(ecosystem, name, "metadata", None, "Source could not be inspected", "unknown", Some(&reason)), warnings);
            return;
        }
    };
    match name {
        "package.json" => parse_node_json(&text, findings, warnings),
        "composer.json" => parse_composer(&text, findings, warnings),
        "Cargo.toml" | "rust-toolchain.toml" => parse_toml(&text, name, findings, warnings),
        "pom.xml" => parse_pom(&text, findings, warnings),
        ".nvmrc" | ".node-version" => {
            let raw = text.trim().to_string();
            let valid = semver::Version::parse(&raw).is_ok();
            push_limited(findings, finding("node", name, "version", Some(raw.clone()), if valid { "Explicit Node.js version" } else { "Unsupported Node.js version alias or syntax" }, "unknown", if valid { Some("Version extracted; local compatibility comparison is pending.") } else { Some("Only explicit semantic versions are accepted; aliases are Unknown.") }), warnings);
        }
        _ => {}
    }
}


#[cfg(windows)]
#[tauri::command]
pub fn pick_project_folder() -> Result<Option<String>, String> {
    use windows::{
        core::Interface,
        Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
        Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS},
    };

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .map_err(|error| format!("Could not initialize the native folder picker: {error}"))?;
        let result = (|| {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                .map_err(|error| format!("Could not create the native folder picker: {error}"))?;
            let mut options = dialog.GetOptions()
                .map_err(|error| format!("Could not read folder picker options: {error}"))?;
            options |= FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM;
            dialog.SetOptions(options)
                .map_err(|error| format!("Could not configure folder picker: {error}"))?;
            match dialog.Show(windows::Win32::Foundation::HWND(0)) {
                Ok(()) => {}
                Err(error) if error.code() == windows::core::HRESULT(0x800704C7_u32 as i32) => return Ok(None),
                Err(error) => return Err(format!("Folder picker failed: {error}")),
            }
            let item = dialog.GetResult()
                .map_err(|error| format!("Could not retrieve selected folder: {error}"))?;
            let path = item.GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|error| format!("Could not read selected folder path: {error}"))?;
            let selected = path.to_string()
                .map_err(|error| format!("Selected folder path is not valid Unicode: {error}"))?;
            windows::Win32::System::Com::CoTaskMemFree(Some(path.0 as *const _));
            Ok(Some(selected))
        })();
        CoUninitialize();
        result
    }
}

#[cfg(not(windows))]
#[tauri::command]
pub fn pick_project_folder() -> Result<Option<String>, String> {
    Err("The native project folder picker is supported only on Windows.".into())
}

#[tauri::command]
pub async fn inspect_project_requirements(folder_path: String) -> Result<RequirementsSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || inspect_folder(&folder_path))
        .await.map_err(|error| error.to_string())?
}

fn inspect_folder(folder: &str) -> Result<RequirementsSnapshot, String> {
    let selected = PathBuf::from(folder);
    let root = selected.canonicalize().map_err(|error| format!("Selected folder is unavailable: {error}"))?;
    if !root.is_dir() { return Err("Selected inspection target is not a folder.".into()); }
    let mut remaining = MAX_TOTAL_BYTES;
    let mut findings = Vec::new();
    let mut warnings = Vec::new();
    for source in SOURCES {
        inspect_file(&root, source, &mut remaining, &mut findings, &mut warnings);
    }
    if findings.is_empty() {
        return Ok(RequirementsSnapshot {
            selected_folder: root.to_string_lossy().into_owned(),
            inspected_at: now(), state: "empty".into(), findings,
            warnings: vec!["No recognized v1 metadata was found at the selected folder root.".into()],
        });
    }
    Ok(RequirementsSnapshot {
        selected_folder: root.to_string_lossy().into_owned(), inspected_at: now(),
        state: "inspected".into(), findings, warnings,
    })
}


fn normalized_version(raw: &str) -> Option<semver::Version> {
    let value = raw.trim().trim_start_matches('v');
    if let Ok(version) = semver::Version::parse(value) { return Some(version); }
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() == 1 && parts[0].chars().all(|ch| ch.is_ascii_digit()) {
        return semver::Version::parse(&format!("{}.0.0", value)).ok();
    }
    if parts.len() == 2 && parts.iter().all(|part| part.chars().all(|ch| ch.is_ascii_digit())) {
        return semver::Version::parse(&format!("{}.0", value)).ok();
    }
    None
}

fn tool_id(ecosystem: &str) -> Option<ToolId> {
    match ecosystem {
        "node" => Some(ToolId::Node),
        "php" => Some(ToolId::Php),
        "rust" => Some(ToolId::Rustc),
        "java" => Some(ToolId::Java),
        _ => None,
    }
}

fn compare_with_inventory(findings: &mut [RequirementFinding]) {
    let inventory = environment::collect_inventory();
    for item in findings.iter_mut() {
        if item.status == "unknown" {
            let raw = match item.raw_value.as_deref() { Some(raw) => raw, None => continue };
            if item.field == "config.platform.php" || item.field == "toolchain.channel" {
                continue;
            }
            let id = match tool_id(&item.ecosystem) { Some(id) => id, None => continue };
            let detected = inventory.tools.iter().find(|tool| tool.tool == id);
            if detected.is_some_and(|tool| tool.status == "inspectionError") {
                item.reason = Some("Local inventory is incomplete; compatibility cannot be established.".into());
                continue;
            }
            let installations = detected.map(|tool| &tool.installations);
            let versions: Vec<semver::Version> = installations.into_iter().flatten()
                .filter_map(|installation| installation.normalized_version.as_deref()
                    .or(installation.version.as_deref()).and_then(normalized_version))
                .collect();

            let requirement = if item.ecosystem == "java" || (item.ecosystem == "rust" && item.field == "package.rust-version") {
                normalized_version(raw).map(|required| {
                    let matches = if item.ecosystem == "java" {\n                        versions.iter().any(|installed| installed.major >= required.major)\n                    } else {\n                        versions.iter().any(|installed| installed >= &required)\n                    };
                    (matches, true)
                })
            } else {
                semver::VersionReq::parse(raw).ok().map(|requirement| {
                    let matches = versions.iter().any(|installed| requirement.matches(installed));
                    (matches, false)
                }).or_else(|| normalized_version(raw).map(|required| {
                    let matches = versions.iter().any(|installed| installed == &required);
                    (matches, false)
                }))
            };

            if let Some((satisfied, _)) = requirement {
                if versions.is_empty() {
                    item.status = if detected.is_some_and(|tool| tool.status == "notFound") { "missing" } else { "unknown" }.into();
                    item.reason = Some("No trustworthy compatible local installation was detected in the approved M2/M3 inventory.".into());
                } else if satisfied {
                    item.status = "satisfied".into();
                    item.reason = Some("At least one detected local installation satisfies this understood requirement.".into());
                } else {
                    item.status = "incompatible".into();
                    item.reason = Some("Detected local installations do not satisfy this understood requirement.".into());
                }
            }
        }
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_secs()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_supported_short_versions_without_guessing_aliases() {
        assert_eq!(normalized_version("22").unwrap().major, 22);
        assert_eq!(normalized_version("8.3").unwrap().minor, 3);
        assert!(normalized_version("lts/*").is_none());
    }

    #[test]
    fn unsupported_node_aliases_remain_unknown() {
        let (interpretation, status, _) = static_constraint("lts/*", "Node.js");
        assert_eq!(status, "unknown");
        assert_eq!(interpretation, "Unsupported constraint syntax");
    }

    #[test]
    fn supported_semver_ranges_are_parsed_without_evaluation() {
        assert!(semver::VersionReq::parse("^20.0.0").is_ok());
        assert!(semver::VersionReq::parse(">=18.0.0, <22.0.0").is_ok());
        assert!(semver::VersionReq::parse("latest").is_err());
    }

    #[test]
    fn metadata_limits_match_the_accepted_contract() {
        assert_eq!(MAX_FILE_BYTES, 1024 * 1024);
        assert_eq!(MAX_TOTAL_BYTES, 4 * 1024 * 1024);
        assert_eq!(MAX_FINDINGS, 32);
    }
}
