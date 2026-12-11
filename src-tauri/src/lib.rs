// winotch: isla tipo "notch" pegada arriba, translúcida.
mod clima;
mod config;
mod estante;
mod info;
mod media;
mod porta;
mod sistema;
mod tareas;
mod web;

use tauri::{Manager, PhysicalPosition};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            media::now_playing,
            media::media_play_pause,
            media::media_next,
            media::media_prev,
            sistema::cambiar_ventana,
            sistema::vista_tareas,
            sistema::vol_subir,
            sistema::vol_bajar,
            sistema::vol_silencio,
            sistema::brillo,
            sistema::abrir_wifi,
            sistema::abrir_bluetooth,
            sistema::abrir_luz_nocturna,
            sistema::abrir_enfoque,
            sistema::abrir_energia,
            clima::clima,
            clima::fijar_ciudad,
            porta::porta_lista,
            porta::porta_copiar,
            porta::porta_borrar_todo,
            estante::estante_lista,
            estante::estante_quitar,
            estante::estante_vaciar,
            estante::estante_abrir,
            estante::estante_carpeta,
            web::web_lista,
            web::web_agregar,
            web::web_quitar,
            web::web_abrir,
            info::info_pc,
            tareas::tareas_lista,
            tareas::tarea_agregar,
            tareas::tarea_marcar,
            tareas::tarea_borrar,
            tareas::recordatorios_lista,
            tareas::recordatorio_agregar,
            tareas::recordatorio_borrar,
            tareas::recordatorio_avisado,
            config::config_leer,
            config::config_guardar,
        ])
        .setup(|app| {
            let win = app.get_webview_window("main").unwrap();

            // Pegar la ventana ARRIBA, al centro de la pantalla.
            if let Some(monitor) = win.primary_monitor().ok().flatten() {
                let screen = monitor.size();
                if let Ok(win_size) = win.outer_size() {
                    let x = (screen.width as i32 - win_size.width as i32) / 2;
                    let _ = win.set_position(PhysicalPosition::new(x, 0));
                }
            }

            // Cargar portapapeles y estante guardados en disco.
            porta::init(app.handle());
            estante::init(app.handle());

            // Vigilante del portapapeles: revisa cada 1 segundo en un hilo.
            std::thread::spawn(|| loop {
                porta::revisar();
                std::thread::sleep(std::time::Duration::from_secs(1));
            });

            Ok(())
        })
        .on_window_event(|_win, event| {
            // Cuando sueltan archivos en la isla, los guardamos en el estante.
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                estante::agregar(paths.clone());
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
