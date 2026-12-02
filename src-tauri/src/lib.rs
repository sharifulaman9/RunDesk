mod runner;
mod store;

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use runner::{Event, Manager};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use store::Project;
use tauri::{Emitter, Manager as _, State};

struct AppState {
    mgr: Manager,
    store_path: PathBuf,
    projects: Mutex<Vec<Project>>,
}

#[derive(Clone, Serialize)]
struct OutputPayload {
    id: String,
    /// raw terminal bytes, base64 encoded so colors and symbols survive
    data: String,
}

#[derive(Clone, Serialize)]
struct ExitPayload {
    id: String,
    code: Option<u32>,
}

fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("p{nanos:x}")
}

#[tauri::command]
fn list_projects(state: State<AppState>) -> Vec<Project> {
    state.projects.lock().unwrap().clone()
}

#[tauri::command]
fn save_project(state: State<AppState>, mut project: Project) -> Result<Project, String> {
    project.name = project.name.trim().to_string();
    project.dir = project.dir.trim().to_string();
    project.cmd = project.cmd.trim().to_string();
    if project.name.is_empty() || project.dir.is_empty() || project.cmd.is_empty() {
        return Err("Name, folder and command are all required.".into());
    }
    let mut list = state.projects.lock().unwrap();
    if project.id.is_empty() {
        project.id = new_id();
        list.push(project.clone());
    } else if let Some(slot) = list.iter_mut().find(|p| p.id == project.id) {
        *slot = project.clone();
    } else {
        list.push(project.clone());
    }
    store::save(&state.store_path, &list)?;
    Ok(project)
}

#[tauri::command]
fn remove_project(state: State<AppState>, id: String) -> Result<(), String> {
    let _ = state.mgr.stop(&id);
    let mut list = state.projects.lock().unwrap();
    list.retain(|p| p.id != id);
    store::save(&state.store_path, &list)
}

#[tauri::command]
fn start_project(state: State<AppState>, id: String, cols: u16, rows: u16) -> Result<(), String> {
    let project = state
        .projects
        .lock()
        .unwrap()
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or_else(|| "Project not found.".to_string())?;
    state.mgr.start(&id, &project.dir, &project.cmd, cols, rows)
}

#[tauri::command]
fn stop_project(state: State<AppState>, id: String) -> Result<(), String> {
    state.mgr.stop(&id)
}

#[tauri::command]
fn write_terminal(state: State<AppState>, id: String, data: String) -> Result<(), String> {
    state.mgr.write(&id, data.as_bytes())
}

#[tauri::command]
fn resize_terminal(state: State<AppState>, id: String, cols: u16, rows: u16) -> Result<(), String> {
    state.mgr.resize(&id, cols, rows)
}

#[tauri::command]
fn running_ids(state: State<AppState>) -> Vec<String> {
    state.mgr.running_ids()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let emit: Arc<dyn Fn(Event) + Send + Sync> = Arc::new(move |ev| match ev {
                Event::Output { id, data } => {
                    let _ = handle.emit(
                        "pty-output",
                        OutputPayload {
                            id,
                            data: B64.encode(data),
                        },
                    );
                }
                Event::Exit { id, code } => {
                    let _ = handle.emit("project-exit", ExitPayload { id, code });
                }
            });

            let store_path = app.path().app_config_dir()?.join("projects.json");
            let projects = store::load(&store_path);
            app.manage(AppState {
                mgr: Manager::new(emit),
                store_path,
                projects: Mutex::new(projects),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_projects,
            save_project,
            remove_project,
            start_project,
            stop_project,
            write_terminal,
            resize_terminal,
            running_ids
        ])
        .build(tauri::generate_context!())
        .expect("error while building RunDeck")
        .run(|app, event| {
            // closing the app stops every project it started
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    state.mgr.stop_all();
                }
            }
        });
}
