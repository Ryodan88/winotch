// Cajón web: guarda sitios favoritos y los abre en el navegador.
// La lista se guarda en disco para que no se pierda al cerrar.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Sitio {
    pub nombre: String,
    pub url: String,
}

fn ruta(app: &tauri::AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    app.path().app_config_dir().ok().map(|mut p| {
        p.push("sitios.json");
        p
    })
}

fn cargar(app: &tauri::AppHandle) -> Vec<Sitio> {
    ruta(app)
        .and_then(|r| std::fs::read_to_string(r).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn grabar(app: &tauri::AppHandle, lista: &[Sitio]) {
    if let Some(r) = ruta(app) {
        if let Some(dir) = r.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(t) = serde_json::to_string(lista) {
            let _ = std::fs::write(r, t);
        }
    }
}

// Normaliza: si no trae http, le pone https://
fn normaliza(url: &str) -> String {
    let u = url.trim();
    if u.starts_with("http://") || u.starts_with("https://") {
        u.to_string()
    } else {
        format!("https://{}", u)
    }
}

// ===== Comandos =====

#[tauri::command]
pub fn web_lista(app: tauri::AppHandle) -> Vec<Sitio> {
    cargar(&app)
}

#[tauri::command]
pub fn web_agregar(app: tauri::AppHandle, nombre: String, url: String) -> Vec<Sitio> {
    let mut lista = cargar(&app);
    let nombre = if nombre.trim().is_empty() {
        url.trim().to_string()
    } else {
        nombre.trim().to_string()
    };
    lista.push(Sitio {
        nombre,
        url: normaliza(&url),
    });
    grabar(&app, &lista);
    lista
}

#[tauri::command]
pub fn web_quitar(app: tauri::AppHandle, url: String) -> Vec<Sitio> {
    let mut lista = cargar(&app);
    lista.retain(|s| s.url != url);
    grabar(&app, &lista);
    lista
}

#[tauri::command]
pub fn web_abrir(url: String) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", &url])
            .creation_flags(0x08000000)
            .spawn();
    }
}
