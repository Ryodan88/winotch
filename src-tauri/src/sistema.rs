// Funciones del sistema: cambiar ventana, volumen, brillo, Wi-Fi, Bluetooth.

#[cfg(windows)]
mod win {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, VIRTUAL_KEY,
    };

    // Teclas que usamos
    const VK_MENU: u16 = 0x12; // Alt
    const VK_LWIN: u16 = 0x5B; // Windows
    const VK_TAB: u16 = 0x09; // Tab
    const VK_V: u16 = 0x56; // V
    const VK_VOLUME_MUTE: u16 = 0xAD;
    const VK_VOLUME_DOWN: u16 = 0xAE;
    const VK_VOLUME_UP: u16 = 0xAF;

    fn key(vk: u16, up: bool) -> INPUT {
        let flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn enviar(inputs: &[INPUT]) {
        unsafe {
            SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    // Toca una sola tecla (abajo + arriba)
    fn tap(vk: u16) {
        enviar(&[key(vk, false), key(vk, true)]);
    }

    // Alt+Tab: mantener Alt, tocar Tab, soltar Alt.
    pub fn alt_tab() {
        enviar(&[
            key(VK_MENU, false),
            key(VK_TAB, false),
            key(VK_TAB, true),
            key(VK_MENU, true),
        ]);
    }

    // Win+Tab: vista de tareas.
    pub fn win_tab() {
        enviar(&[
            key(VK_LWIN, false),
            key(VK_TAB, false),
            key(VK_TAB, true),
            key(VK_LWIN, true),
        ]);
    }

    // Win+V: historial del portapapeles de Windows (con imágenes).
    pub fn win_v() {
        enviar(&[
            key(VK_LWIN, false),
            key(VK_V, false),
            key(VK_V, true),
            key(VK_LWIN, true),
        ]);
    }

    pub fn vol_up() { tap(VK_VOLUME_UP); }
    pub fn vol_down() { tap(VK_VOLUME_DOWN); }
    pub fn vol_mute() { tap(VK_VOLUME_MUTE); }
}

#[cfg(not(windows))]
mod win {
    pub fn alt_tab() {}
    pub fn win_tab() {}
    pub fn win_v() {}
    pub fn vol_up() {}
    pub fn vol_down() {}
    pub fn vol_mute() {}
}

// Brillo: usamos WMI por PowerShell (sin librería extra).
#[cfg(windows)]
fn set_brillo(pct: u8) {
    let pct = pct.min(100);
    let _ = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1,{})",
                pct
            ),
        ])
        .creation_flags(0x08000000) // sin ventana negra
        .spawn();
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(not(windows))]
fn set_brillo(_pct: u8) {}

// Abrir paneles rápidos de Windows (lo seguro para Wi-Fi/Bluetooth).
#[cfg(windows)]
fn abrir(uri: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/c", "start", "", uri])
        .creation_flags(0x08000000)
        .spawn();
}
#[cfg(not(windows))]
fn abrir(_uri: &str) {}

// ===== Comandos para la isla =====

// Recentra la ventana arriba al centro de la pantalla.
#[tauri::command]
pub fn recentrar(win: tauri::WebviewWindow) {
    if let Some(monitor) = win.primary_monitor().ok().flatten() {
        let screen = monitor.size();
        if let Ok(win_size) = win.outer_size() {
            let x = (screen.width as i32 - win_size.width as i32) / 2;
            let _ = win.set_position(tauri::PhysicalPosition::new(x, 0));
        }
    }
}

#[tauri::command]
pub fn cambiar_ventana() { win::alt_tab() }

#[tauri::command]
pub fn vista_tareas() { win::win_tab() }

#[tauri::command]
pub fn abrir_win_v() { win::win_v() }

#[tauri::command]
pub fn vol_subir() { win::vol_up() }

#[tauri::command]
pub fn vol_bajar() { win::vol_down() }

#[tauri::command]
pub fn vol_silencio() { win::vol_mute() }

#[tauri::command]
pub fn brillo(pct: u8) { set_brillo(pct) }

#[tauri::command]
pub fn abrir_wifi() { abrir("ms-settings:network-wifi") }

#[tauri::command]
pub fn abrir_bluetooth() { abrir("ms-settings:bluetooth") }

#[tauri::command]
pub fn abrir_luz_nocturna() { abrir("ms-settings:nightlight") }

#[tauri::command]
pub fn abrir_enfoque() { abrir("ms-settings:focus-assist") }

#[tauri::command]
pub fn abrir_energia() { abrir("ms-settings:powersleep") }
