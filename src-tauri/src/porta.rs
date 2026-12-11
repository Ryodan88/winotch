// Portapapeles: guarda el historial de lo que copias.
// Ahora guarda TEXTO, ENLACES e IMÁGENES. Se graba en disco. Máx 30 items.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
pub struct Item {
    pub id: u64,
    pub tipo: String,   // "texto", "enlace" o "imagen"
    pub texto: String,  // para texto/enlace: el texto. para imagen: vacío.
    pub imagen: String, // para imagen: data URL PNG (miniatura). si no, vacío.
}

#[derive(Default)]
struct Estado {
    items: Vec<Item>,
    ultimo: String, // huella del último item visto, para no repetir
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

// Convierte una imagen del portapapeles (RGBA) a PNG en base64 (miniatura).
fn imagen_a_dataurl(img: &arboard::ImageData) -> Option<String> {
    use base64::Engine;
    use image::{ImageBuffer, Rgba};

    let w = img.width as u32;
    let h = img.height as u32;
    if w == 0 || h == 0 {
        return None;
    }
    let buf: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(w, h, img.bytes.clone().into_owned())?;

    // achicar a máx 200px de ancho para que el archivo no sea enorme
    let max_w = 200u32;
    let img2 = if w > max_w {
        let nh = (h * max_w) / w;
        image::imageops::resize(&buf, max_w, nh, image::imageops::FilterType::Triangle)
    } else {
        buf
    };

    // codificar a PNG en memoria
    let mut png: Vec<u8> = Vec::new();
    {
        use std::io::Cursor;
        let mut cursor = Cursor::new(&mut png);
        if image::DynamicImage::ImageRgba8(img2)
            .write_to(&mut cursor, image::ImageFormat::Png)
            .is_err()
        {
            return None;
        }
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
    Some(format!("data:image/png;base64,{}", b64))
}

// Revisa el portapapeles: primero texto; si no hay, intenta imagen.
pub fn revisar() {
    let mut clip = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(_) => return,
    };

    // 1) ¿texto?
    if let Ok(texto) = clip.get_text() {
        let texto = texto.trim().to_string();
        if !texto.is_empty() {
            agregar_texto(texto);
            return;
        }
    }

    // 2) ¿imagen?
    if let Ok(img) = clip.get_image() {
        if let Some(dataurl) = imagen_a_dataurl(&img) {
            agregar_imagen(dataurl);
        }
    }
}

fn agregar_texto(texto: String) {
    let mut st = match HIST.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    let huella = format!("T:{}", texto);
    if huella == st.ultimo {
        return;
    }
    st.ultimo = huella;
    st.items.retain(|i| !(i.tipo != "imagen" && i.texto == texto));

    if st.siguiente_id == 0 {
        st.siguiente_id = 1;
    }
    let id = st.siguiente_id;
    st.siguiente_id += 1;
    let tipo = if es_enlace(&texto) { "enlace" } else { "texto" };
    st.items.insert(
        0,
        Item {
            id,
            tipo: tipo.to_string(),
            texto,
            imagen: String::new(),
        },
    );
    if st.items.len() > MAX {
        st.items.truncate(MAX);
    }
    grabar(&st);
}

fn agregar_imagen(dataurl: String) {
    let mut st = match HIST.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    // huella: primeros 64 chars de la imagen (suficiente para no repetir)
    let huella = format!("I:{}", &dataurl[..dataurl.len().min(64)]);
    if huella == st.ultimo {
        return;
    }
    st.ultimo = huella;

    if st.siguiente_id == 0 {
        st.siguiente_id = 1;
    }
    let id = st.siguiente_id;
    st.siguiente_id += 1;
    st.items.insert(
        0,
        Item {
            id,
            tipo: "imagen".to_string(),
            texto: String::new(),
            imagen: dataurl,
        },
    );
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

// Vuelve a copiar un texto al portapapeles.
#[tauri::command]
pub fn porta_copiar(texto: String) {
    if let Ok(mut c) = arboard::Clipboard::new() {
        let _ = c.set_text(texto.clone());
    }
    if let Ok(mut st) = HIST.lock() {
        st.ultimo = format!("T:{}", texto);
    }
}

#[tauri::command]
pub fn porta_borrar_todo() {
    if let Ok(mut st) = HIST.lock() {
        st.items.clear();
        grabar(&st);
    }
}
