use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const STATE_FILE: &str = "runtime-switching.json";
const MAX_AUDIT_RECORDS: usize = 20;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeTarget {
    pub tool: String,
    pub version: String,
    pub executable_path: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePreview {
    pub scope: String,
    pub target: RuntimeTarget,
    pub current_path: String,
    pub proposed_path: String,
    pub added_entries: Vec<String>,
    pub removed_entries: Vec<String>,
    pub persistence: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnershipPayload {
    schema_version: u32,
    managed_entries: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnershipEnvelope {
    payload: OwnershipPayload,
    checksum: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuditRecord {
    timestamp: u64,
    runtime: String,
    version: String,
    executable_path: String,
    scope: String,
    change_summary: String,
    operation_result: String,
    verification_result: String,
    rollback_result: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserOperation {
    before_path: String,
    written_path: String,
    registry_type: u32,
    runtime: RuntimeTarget,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatePayload {
    schema_version: u32,
    ownership: OwnershipEnvelope,
    last_user_operation: Option<UserOperation>,
    audit: Vec<AuditRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StateEnvelope {
    payload: StatePayload,
    checksum: String,
}

fn state_directory() -> Result<PathBuf, String> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "LOCALAPPDATA is unavailable.".to_string())?;
    Ok(local.join("DevEnvManager"))
}

fn state_path() -> Result<PathBuf, String> {
    Ok(state_directory()?.join(STATE_FILE))
}

fn checksum<T: Serialize>(value: &T) -> Result<String, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn read_state() -> Result<Option<StatePayload>, String> {
    let path = state_path()?;
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not read runtime ownership state: {error}")),
    };
    let envelope: StateEnvelope = serde_json::from_slice(&bytes)
        .map_err(|_| "Runtime ownership state is malformed; User switching is blocked.".to_string())?;
    if envelope.payload.schema_version != 1
        || envelope.payload.ownership.payload.schema_version != 1
        || checksum(&envelope.payload)? != envelope.checksum
        || checksum(&envelope.payload.ownership.payload)? != envelope.payload.ownership.checksum
    {
        return Err("Runtime ownership state failed integrity validation; User switching is blocked.".into());
    }
    Ok(Some(envelope.payload))
}

fn write_state(payload: StatePayload) -> Result<(), String> {
    let directory = state_directory()?;
    fs::create_dir_all(&directory).map_err(|error| format!("Could not create DEM state directory: {error}"))?;
    let ownership_checksum = checksum(&payload.ownership.payload)?;
    let mut payload = payload;
    payload.ownership.checksum = ownership_checksum;
    let envelope = StateEnvelope { checksum: checksum(&payload)?, payload };
    let bytes = serde_json::to_vec_pretty(&envelope).map_err(|error| error.to_string())?;
    let destination = directory.join(STATE_FILE);
    let temporary = directory.join(format!("runtime-switching.{}.tmp", std::process::id()));
    fs::write(&temporary, bytes).map_err(|error| format!("Could not write temporary state: {error}"))?;
    replace_file(&temporary, &destination)
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH};
    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination.as_os_str().encode_wide().chain(Some(0)).collect();
    let result = unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) };
    if result == 0 { return Err(std::io::Error::last_os_error().to_string()); }
    Ok(())
}

#[cfg(not(windows))]
fn replace_file(_source: &Path, _destination: &Path) -> Result<(), String> {
    Err("Runtime switching is supported only on Windows.".into())
}


#[cfg(windows)]
fn notify_environment_change() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };
    let setting: Vec<u16> = std::ffi::OsStr::new("Environment").encode_wide().chain(Some(0)).collect();
    let mut result = 0usize;
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(setting.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            5000,
            &mut result,
        );
    }
}

#[cfg(not(windows))]
fn notify_environment_change() {}
\nfn normalized_entry(value: &str) -> String {
    value.trim().trim_matches('"').trim_end_matches(['\\', '/']).to_lowercase()
}

fn runtime_directory(target: &RuntimeTarget) -> Result<String, String> {
    let path = Path::new(&target.executable_path);
    if !path.is_absolute() || !path.is_file() {
        return Err("Selected runtime executable is missing or is not an absolute file path.".into());
    }
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_ascii_lowercase();
    let expected = match target.tool.as_str() {
        "node" => "node.exe",
        "php" => "php.exe",
        "java" => "java.exe",
        "rustc" => "rustc.exe",
        "cargo" => "cargo.exe",
        _ => return Err("This tool cannot be selected as a runtime.".into()),
    };
    if name != expected { return Err("Selected executable does not match its runtime identity.".into()); }
    path.parent().map(|parent| parent.to_string_lossy().into_owned())
        .ok_or_else(|| "Selected executable has no parent directory.".into())
}

fn build_preview(current: &str, target: RuntimeTarget, scope: &str, managed: &[String]) -> Result<RuntimePreview, String> {
    if scope != "process" && scope != "user" { return Err("Only Process and User scopes are supported.".into()); }
    let directory = runtime_directory(&target)?;
    let current_entries: Vec<String> = current.split(';').map(str::to_string).collect();
    let managed_normalized: Vec<String> = managed.iter().map(|entry| normalized_entry(entry)).collect();
    let mut retained: Vec<String> = current_entries.iter()
        .filter(|entry| !managed_normalized.contains(&normalized_entry(entry)))
        .cloned().collect();
    let exists = retained.iter().any(|entry| normalized_entry(entry) == normalized_entry(&directory));
    if !exists { retained.insert(0, directory.clone()); }
    let proposed = retained.join(";");
    let removed_entries = current_entries.iter()
        .filter(|entry| managed_normalized.contains(&normalized_entry(entry)))
        .cloned().collect();
    let added_entries = if exists { Vec::new() } else { vec![directory] };
    Ok(RuntimePreview {
        scope: scope.into(), target, current_path: current.into(), proposed_path: proposed,
        added_entries, removed_entries,
        persistence: if scope == "user" { "Persistent for future processes".into() } else { "DEM child-process environment only".into() },
        note: if scope == "user" { "Existing processes keep their inherited environment; open a new terminal or application.".into() } else { "This preview does not modify the parent terminal or unrelated processes.".into() },
    })
}

#[cfg(windows)]
fn read_user_path() -> Result<(String, u32), String> {
    use winreg::{enums::{HKEY_CURRENT_USER, KEY_READ}, RegKey};
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ)
        .map_err(|error| format!("Could not open current-user environment registry key: {error}"))?;
    let value = key.get_raw_value("Path").map_err(|error| format!("Could not read User PATH: {error}"))?;
    let text = String::from_utf16(&value.bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect::<Vec<_>>())
        .map_err(|_| "User PATH contains invalid UTF-16.".to_string())?;
    Ok((text.trim_end_matches('\0').into(), value.vtype.0))
}

#[cfg(windows)]
fn write_user_path(value: &str, registry_type: u32) -> Result<(), String> {
    use winreg::{enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE}, RegKey, RegValue};
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
        .map_err(|error| format!("Could not open current-user environment registry key: {error}"))?;
    let mut bytes = Vec::new();
    for unit in value.encode_utf16().chain(Some(0)) { bytes.extend_from_slice(&unit.to_le_bytes()); }
    key.set_raw_value("Path", &RegValue { bytes, vtype: winreg::enums::RegType(registry_type) })
        .map_err(|error| format!("Could not update User PATH: {error}"))
}

#[cfg(not(windows))]
fn read_user_path() -> Result<(String, u32), String> {
    Err("User runtime switching is supported only on Windows.".into())
}
#[cfg(not(windows))]
fn write_user_path(_value: &str, _registry_type: u32) -> Result<(), String> {
    Err("User runtime switching is supported only on Windows.".into())
}

#[tauri::command]
pub fn preview_runtime_switch(target: RuntimeTarget, scope: String) -> Result<RuntimePreview, String> {
    let managed = read_state()?.map(|state| state.ownership.payload.managed_entries).unwrap_or_default();
    if scope == "process" {
        let current = std::env::var("PATH").unwrap_or_default();
        return build_preview(&current, target, &scope, &managed);
    }
    let (current, _) = read_user_path()?;
    build_preview(&current, target, &scope, &managed)
}

#[tauri::command]
pub fn apply_user_runtime_switch(target: RuntimeTarget, confirmed: bool) -> Result<RuntimePreview, String> {
    if !confirmed { return Err("User PATH update was not confirmed; no changes were made.".into()); }
    let state = read_state()?;
    let (before, registry_type) = read_user_path()?;
    let managed = state.as_ref().map(|item| item.ownership.payload.managed_entries.clone()).unwrap_or_default();
    let preview = build_preview(&before, target.clone(), "user", &managed)?;
    if preview.proposed_path == before { return Ok(preview); }

    let revalidated = runtime_directory(&target)?;
    if !Path::new(&target.executable_path).is_file() { return Err("Selected runtime changed before apply.".into()); }
    if !preview.added_entries.is_empty() && normalized_entry(&preview.added_entries[0]) != normalized_entry(&revalidated) {
        return Err("Runtime preview changed before apply.".into());
    }
    write_user_path(&preview.proposed_path, registry_type)?;
    let (after, after_type) = read_user_path()?;
    if after != preview.proposed_path || after_type != registry_type {
        return Err("User PATH read-back did not match the requested value. Inspect the current setting before retrying.".into());
    }

    let mut payload = state.unwrap_or_else(|| StatePayload {
        schema_version: 1,
        ownership: OwnershipEnvelope { payload: OwnershipPayload { schema_version: 1, managed_entries: Vec::new() }, checksum: String::new() },
        last_user_operation: None,
        audit: Vec::new(),
    });
    for entry in &preview.added_entries {
        if !payload.ownership.payload.managed_entries.iter().any(|existing| normalized_entry(existing) == normalized_entry(entry)) {
            payload.ownership.payload.managed_entries.push(entry.clone());
        }
    }
    payload.last_user_operation = Some(UserOperation { before_path: before, written_path: after, registry_type, runtime: target.clone() });
    payload.audit.push(AuditRecord {
        timestamp: now(), runtime: target.tool, version: target.version, executable_path: target.executable_path,
        scope: "user".into(), change_summary: format!("Added {} managed PATH entry; retained unrelated entries.", preview.added_entries.len()),
        operation_result: "written".into(), verification_result: "registry read-back matched".into(), rollback_result: None,
    });
    if payload.audit.len() > MAX_AUDIT_RECORDS {
        let excess = payload.audit.len() - MAX_AUDIT_RECORDS;
        payload.audit.drain(0..excess);
    }
    write_state(payload)?;
    Ok(preview)
}

#[tauri::command]
pub fn rollback_user_runtime_switch(confirmed: bool) -> Result<(), String> {
    if !confirmed { return Err("Rollback was not confirmed; no changes were made.".into()); }
    let mut state = read_state()?.ok_or_else(|| "No valid DEM runtime-switching state exists.".to_string())?;
    let operation = state.last_user_operation.clone().ok_or_else(|| "No User operation is available to roll back.".to_string())?;
    let (current, registry_type) = read_user_path()?;
    if current != operation.written_path || registry_type != operation.registry_type {
        return Err("Rollback stopped because User PATH changed outside DEM. External changes were preserved.".into());
    }
    write_user_path(&operation.before_path, operation.registry_type)?;
    let (restored, restored_type) = read_user_path()?;
    if restored != operation.before_path || restored_type != operation.registry_type {
        return Err("Rollback read-back verification failed.".into());
    }
    let managed_directory = Path::new(&operation.runtime.executable_path)
        .parent().map(|path| path.to_string_lossy().into_owned());
    if let Some(directory) = managed_directory {
        state.ownership.payload.managed_entries.retain(|entry| normalized_entry(entry) != normalized_entry(&directory));
    }
    state.last_user_operation = None;
    if let Some(record) = state.audit.last_mut() { record.rollback_result = Some("restored and verified".into()); }
    write_state(state)
}

#[tauri::command]
pub fn launch_runtime_probe(target: RuntimeTarget) -> Result<String, String> {
    use std::{process::{Command, Stdio}, thread, time::{Duration, Instant}};
    let directory = runtime_directory(&target)?;
    let executable = Path::new(&target.executable_path);
    let mut command = Command::new(executable);
    let mut path_entries = vec![directory];
    if let Some(existing) = std::env::var_os("PATH") { path_entries.extend(std::env::split_paths(&existing).map(|path| path.to_string_lossy().into_owned())); }
    command.env("PATH", path_entries.join(";"));
    let argument = if target.tool == "java" { "-version" } else { "--version" };
    let mut child = command.arg(argument).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|error| format!("Could not launch selected runtime probe: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if child.try_wait().map_err(|error| error.to_string())?.is_some() { break; }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Selected runtime probe timed out after 3 seconds.".into());
        }
        thread::sleep(Duration::from_millis(25));
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    if !status.success() { return Err("Selected runtime probe exited unsuccessfully.".into()); }
    Ok(format!("Selected runtime probe completed successfully (exit code {}).", status.code().unwrap_or_default()))
