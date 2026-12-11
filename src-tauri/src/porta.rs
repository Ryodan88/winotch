// Portapapeles: guarda el historial de textos y enlaces que copias.
// Se graba en disco para que no se pierda al cerrar. Máx 30 items.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
pub struct Item {
    pub id: u64,
    pub texto: String,
    pub es_enlace: bool,
}

#[derive(Default)]
struct Estado {
    items: Vec<Item>,
    ultimo: String,
    siguiente_id: u64,
}

static HIST: Mutex<Estado> = Mutex::new(Estado {
    items: Vec::new(),
    ultimo: String::new(),
    siguiente_id: 1,
});
static RUTA: Mutex<Option<PathBuf>> = Mutex::new(None);

const MAX: usize = 30;

#[derive(Serialize, Deserialize, Default)]
struct Guardado {
    items: Vec<Item>,
    siguiente_id: u64,
}

fn es_enlace(t: &str) -> bool {
    let t = t.trim();
    t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.")
}

fn grabar(st: &Estado) {
    let ruta = match RUTA.lock().ok().and_then(|r| r.clone()) {
        Some(r) => r,
        None => return,
    };
    if let Some(dir) = ruta.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let g = Guardado {
        items: st.items.clone(),
        siguiente_id: st.siguiente_id,
    };
    if let Ok(txt) = serde_json::to_string(&g) {
        let _ = std::fs::write(ruta, txt);
    }
}

pub fn init(app: &tauri::AppHandle) {
    use tauri::Manager;
    let ruta = app.path().app_config_dir().ok().map(|mut p| {
        p.push("portapapeles.json");
        p
    });
    if let Some(r) = ruta.clone() {
        if let Ok(txt) = std::fs::read_to_string(&r) {
            if let Ok(g) = serde_json::from_str::<Guardado>(&txt) {
                if let Ok(mut st) = HIST.lock() {
                    st.items = g.items;
                    st.siguiente_id = g.siguiente_id.max(1);
                }
            }
        }
    }
    if let Ok(mut rr) = RUTA.lock() {
        *rr = ruta;
    }
}

pub fn revisar() {
    let texto = match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
        Ok(t) => t,
        Err(_) => return,
    };
    let texto = texto.trim().to_string();
    if texto.is_empty() {
        return;
    }
    let mut st = match HIST.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    if texto == st.ultimo {
        return;
    }
    st.ultimo = texto.clone();
    st.items.retain(|i| i.texto != texto);
    if st.siguiente_id == 0 {
        st.siguiente_id = 1;
    }
    let id = st.siguiente_id;
    st.siguiente_id += 1;
    let enlace = es_enlace(&texto);
    st.items.insert(0, Item { id, texto, es_enlace: enlace });
    if st.items.len() > MAX {
        st.items.truncate(MAX);
    }
    grabar(&st);
}

// ===== Comandos =====

#[tauri::command]
pub fn porta_lista() -> Vec<Item> {
    HIST.lock().map(|s| s.items.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn porta_copiar(texto: String) {
    if let Ok(mut c) = arboard::Clipboard::new() {
        let _ = c.set_text(texto.clone());
    }
    if let Ok(mut st) = HIST.lock() {
        st.ultimo = texto;
    }
}

#[tauri::command]
pub fn porta_borrar_todo() {
    if let Ok(mut st) = HIST.lock() {
        st.items.clear();
        grabar(&st);
    }
}
