// Estante de archivos: guarda rutas de archivos que arrastras a la isla.
// Solo guarda la RUTA (no copia el archivo). Ahora SÍ se graba en disco.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
pub struct Archivo {
    pub ruta: String,
    pub nombre: String,
    pub ext: String, // extensión en minúsculas (png, pdf, mp3…)
}

static ESTANTE: Mutex<Vec<Archivo>> = Mutex::new(Vec::new());
static RUTA: Mutex<Option<PathBuf>> = Mutex::new(None);

fn a_archivo(p: &PathBuf) -> Archivo {
    let nombre = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = p
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    Archivo {
        ruta: p.to_string_lossy().to_string(),
        nombre,
        ext,
    }
}

fn grabar(lista: &[Archivo]) {
    let ruta = match RUTA.lock().ok().and_then(|r| r.clone()) {
        Some(r) => r,
        None => return,
    };
    if let Some(dir) = ruta.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(txt) = serde_json::to_string(lista) {
        let _ = std::fs::write(ruta, txt);
    }
}

// Carga el estante desde disco al arrancar. Llamado una vez desde lib.rs.
pub fn init(app: &tauri::AppHandle) {
    use tauri::Manager;
    let ruta = app.path().app_config_dir().ok().map(|mut p| {
        p.push("estante.json");
        p
    });
    if let Some(r) = ruta.clone() {
        if let Ok(txt) = std::fs::read_to_string(&r) {
            if let Ok(lista) = serde_json::from_str::<Vec<Archivo>>(&txt) {
                if let Ok(mut st) = ESTANTE.lock() {
                    *st = lista;
                }
            }
        }
    }
    if let Ok(mut rr) = RUTA.lock() {
        *rr = ruta;
    }
}

// Agrega archivos soltados (evita repetidos) y graba.
pub fn agregar(paths: Vec<PathBuf>) {
    if let Ok(mut st) = ESTANTE.lock() {
        for p in paths {
            let a = a_archivo(&p);
            if !st.iter().any(|x| x.ruta == a.ruta) {
                st.insert(0, a);
            }
        }
        if st.len() > 40 {
            st.truncate(40);
        }
        grabar(&st);
    }
}

// ===== Comandos =====

#[tauri::command]
pub fn estante_lista() -> Vec<Archivo> {
    ESTANTE.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn estante_quitar(ruta: String) {
    if let Ok(mut st) = ESTANTE.lock() {
        st.retain(|a| a.ruta != ruta);
        grabar(&st);
    }
}

#[tauri::command]
pub fn estante_vaciar() {
    if let Ok(mut st) = ESTANTE.lock() {
        st.clear();
        grabar(&st);
    }
}

// Abre el archivo con su app por defecto.
#[tauri::command]
pub fn estante_abrir(ruta: String) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", &ruta])
            .creation_flags(0x08000000)
            .spawn();
    }
}

// Abre la carpeta que contiene el archivo (y lo selecciona).
#[tauri::command]
pub fn estante_carpeta(ruta: String) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .args(["/select,", &ruta])
            .spawn();
    }
}
