// Clima con ciudad FIJA (no usa tu ubicación real).
// Tú escribes una ciudad una vez; se guarda y queda así hasta cambiarla.
// Datos: Open-Meteo (gratis, sin cuenta).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Ciudad {
    pub nombre: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Serialize, Clone, Default)]
pub struct ClimaResp {
    pub ok: bool,
    pub ciudad: String,
    pub temp: f64,     // grados C
    pub codigo: i64,   // código del tiempo (para el icono)
    pub max: f64,
    pub min: f64,
}

// Dónde se guarda la ciudad elegida.
fn ruta_config(app: &tauri::AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    app.path().app_config_dir().ok().map(|mut p| {
        p.push("ciudad.json");
        p
    })
}

fn guardar_ciudad(app: &tauri::AppHandle, c: &Ciudad) {
    if let Some(ruta) = ruta_config(app) {
        if let Some(dir) = ruta.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(txt) = serde_json::to_string(c) {
            let _ = std::fs::write(ruta, txt);
        }
    }
}

fn leer_ciudad(app: &tauri::AppHandle) -> Option<Ciudad> {
    let ruta = ruta_config(app)?;
    let txt = std::fs::read_to_string(ruta).ok()?;
    serde_json::from_str(&txt).ok()
}

// Busca una ciudad por nombre -> coordenadas (primer resultado).
fn buscar_ciudad(nombre: &str) -> Option<Ciudad> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=es&format=json",
        urlencoding(nombre)
    );
    let resp: serde_json::Value = reqwest::blocking::Client::new()
        .get(&url)
        .send()
        .ok()?
        .json()
        .ok()?;
    let r = resp.get("results")?.as_array()?.first()?;
    Some(Ciudad {
        nombre: r.get("name")?.as_str()?.to_string(),
        lat: r.get("latitude")?.as_f64()?,
        lon: r.get("longitude")?.as_f64()?,
    })
}

// Pide el clima actual para unas coordenadas.
fn pedir_clima(c: &Ciudad) -> Option<ClimaResp> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1",
        c.lat, c.lon
    );
    let resp: serde_json::Value = reqwest::blocking::Client::new()
        .get(&url)
        .send()
        .ok()?
        .json()
        .ok()?;

    let cur = resp.get("current")?;
    let daily = resp.get("daily")?;
    Some(ClimaResp {
        ok: true,
        ciudad: c.nombre.clone(),
        temp: cur.get("temperature_2m")?.as_f64().unwrap_or(0.0),
        codigo: cur.get("weather_code")?.as_i64().unwrap_or(0),
        max: daily.get("temperature_2m_max")?.as_array()?.first()?.as_f64().unwrap_or(0.0),
        min: daily.get("temperature_2m_min")?.as_array()?.first()?.as_f64().unwrap_or(0.0),
    })
}

// Codificación simple para la URL (espacios y acentos).
fn urlencoding(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

// ===== Comandos =====

// Guardar una ciudad nueva (la busca y la guarda). Devuelve el clima.
#[tauri::command]
pub fn fijar_ciudad(app: tauri::AppHandle, nombre: String) -> ClimaResp {
    match buscar_ciudad(&nombre) {
        Some(c) => {
            guardar_ciudad(&app, &c);
            pedir_clima(&c).unwrap_or_default()
        }
        None => ClimaResp::default(), // ok=false: no encontró la ciudad
    }
}

// Clima de la ciudad ya guardada.
#[tauri::command]
pub fn clima(app: tauri::AppHandle) -> ClimaResp {
    match leer_ciudad(&app) {
        Some(c) => pedir_clima(&c).unwrap_or_default(),
        None => ClimaResp::default(), // ok=false: aún no hay ciudad
    }
}
