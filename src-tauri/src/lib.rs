mod environment;
mod runtime_switching;
mod requirements;

#[tauri::command]
async fn get_environment_inventory() -> Result<environment::InventorySnapshot, String> {
    tauri::async_runtime::spawn_blocking(environment::collect_inventory)
        .await
        .map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_environment_inventory,
            runtime_switching::preview_runtime_switch,
            runtime_switching::apply_user_runtime_switch,
            runtime_switching::rollback_user_runtime_switch,
            runtime_switching::launch_runtime_probe,
            requirements::inspect_project_requirements,
            requirements::pick_project_folder,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run DevEnv Manager");
}

#[cfg(test)]
mod tests {
    #[test]
    fn application_crate_has_expected_identity() {
        assert_eq!(env!("CARGO_PKG_NAME"), "devenv-manager");
    }
}
