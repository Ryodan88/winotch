// Tareas (to-do) y recordatorios. Se guardan en disco.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Tarea {
    pub id: u64,
    pub texto: String,
    pub hecha: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Recordatorio {
    pub id: u64,
    pub texto: String,
    pub cuando: i64,   // momento en segundos (epoch), cuándo avisar
    pub avisado: bool, // ya se avisó
    #[serde(default)]
    pub repetir: i64,  // cada cuántos DÍAS se repite (0 = no repite)
}

#[derive(Serialize, Deserialize, Default)]
struct Datos {
    tareas: Vec<Tarea>,
    recordatorios: Vec<Recordatorio>,
    siguiente_id: u64,
}

fn ruta(app: &tauri::AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    app.path().app_config_dir().ok().map(|mut p| {
        p.push("tareas.json");
        p
    })
}

fn cargar(app: &tauri::AppHandle) -> Datos {
    ruta(app)
        .and_then(|r| std::fs::read_to_string(r).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn grabar(app: &tauri::AppHandle, d: &Datos) {
    if let Some(r) = ruta(app) {
        if let Some(dir) = r.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(t) = serde_json::to_string(d) {
            let _ = std::fs::write(r, t);
        }
    }
}

fn nuevo_id(d: &mut Datos) -> u64 {
    if d.siguiente_id == 0 {
        d.siguiente_id = 1;
    }
    let id = d.siguiente_id;
    d.siguiente_id += 1;
    id
}

// ===== TAREAS =====

#[tauri::command]
pub fn tareas_lista(app: tauri::AppHandle) -> Vec<Tarea> {
    cargar(&app).tareas
}

#[tauri::command]
pub fn tarea_agregar(app: tauri::AppHandle, texto: String) -> Vec<Tarea> {
    let mut d = cargar(&app);
    let id = nuevo_id(&mut d);
    d.tareas.push(Tarea {
        id,
        texto: texto.trim().to_string(),
        hecha: false,
    });
    grabar(&app, &d);
    d.tareas
}

#[tauri::command]
pub fn tarea_marcar(app: tauri::AppHandle, id: u64) -> Vec<Tarea> {
    let mut d = cargar(&app);
    if let Some(t) = d.tareas.iter_mut().find(|t| t.id == id) {
        t.hecha = !t.hecha;
    }
    grabar(&app, &d);
    d.tareas
}

#[tauri::command]
pub fn tarea_borrar(app: tauri::AppHandle, id: u64) -> Vec<Tarea> {
    let mut d = cargar(&app);
    d.tareas.retain(|t| t.id != id);
    grabar(&app, &d);
    d.tareas
}

// ===== RECORDATORIOS =====

#[tauri::command]
pub fn recordatorios_lista(app: tauri::AppHandle) -> Vec<Recordatorio> {
    cargar(&app).recordatorios
}

#[tauri::command]
pub fn recordatorio_agregar(
    app: tauri::AppHandle,
    texto: String,
    cuando: i64,
    repetir: i64,
) -> Vec<Recordatorio> {
    let mut d = cargar(&app);
    let id = nuevo_id(&mut d);
    d.recordatorios.push(Recordatorio {
        id,
        texto: texto.trim().to_string(),
        cuando,
        avisado: false,
        repetir: repetir.max(0),
    });
    grabar(&app, &d);
    d.recordatorios
}

#[tauri::command]
pub fn recordatorio_borrar(app: tauri::AppHandle, id: u64) -> Vec<Recordatorio> {
    let mut d = cargar(&app);
    d.recordatorios.retain(|r| r.id != id);
    grabar(&app, &d);
    d.recordatorios
}

// Cuando llega la hora: si el recordatorio se repite, lo reprograma para la
// próxima vez (suma los días). Si no, lo marca como avisado.
#[tauri::command]
pub fn recordatorio_avisado(app: tauri::AppHandle, id: u64) -> Vec<Recordatorio> {
    let mut d = cargar(&app);
    if let Some(r) = d.recordatorios.iter_mut().find(|r| r.id == id) {
        if r.repetir > 0 {
            // reprogramar: sumar los días hasta que quede en el futuro
            let paso = r.repetir * 86400;
            let ahora = ahora_seg();
            while r.cuando <= ahora {
                r.cuando += paso;
            }
            r.avisado = false; // sigue activo para la próxima
        } else {
            r.avisado = true;
        }
    }
    grabar(&app, &d);
    d.recordatorios
}

// Posponer: mueve el aviso N minutos hacia adelante desde ahora.
#[tauri::command]
pub fn recordatorio_posponer(app: tauri::AppHandle, id: u64, minutos: i64) -> Vec<Recordatorio> {
    let mut d = cargar(&app);
    if let Some(r) = d.recordatorios.iter_mut().find(|r| r.id == id) {
        r.cuando = ahora_seg() + minutos.max(1) * 60;
        r.avisado = false;
    }
    grabar(&app, &d);
    d.recordatorios
}

fn ahora_seg() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
