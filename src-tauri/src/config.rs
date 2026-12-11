// Configuración de la isla: tema de color y posición. Se guarda en disco.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub tema: String,      // "negro", "grafito", "azul", "lavanda"
    pub posicion: String,  // "arriba", "derecha", "izquierda"
}

impl Default for Config {
    fn default() -> Self {
        Config {
            tema: "negro".to_string(),
            posicion: "arriba".to_string(),
        }
    }
}

fn ruta(app: &tauri::AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    app.path().app_config_dir().ok().map(|mut p| {
        p.push("config.json");
        p
    })
}

#[tauri::command]
pub fn config_leer(app: tauri::AppHandle) -> Config {
    ruta(&app)
        .and_then(|r| std::fs::read_to_string(r).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn config_guardar(app: tauri::AppHandle, tema: String, posicion: String) -> Config {
    let c = Config { tema, posicion };
    if let Some(r) = ruta(&app) {
        if let Some(dir) = r.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(t) = serde_json::to_string(&c) {
            let _ = std::fs::write(r, t);
        }
    }
    c
}


