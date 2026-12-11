// Datos del PC para los widgets: batería y disco.

use serde::Serialize;

#[derive(Serialize, Default, Clone)]
pub struct InfoPC {
    pub bateria: i32,     // % batería, -1 si no hay (PC de escritorio)
    pub cargando: bool,   // ¿enchufado?
    pub disco_libre: u64, // GB libres en C:
    pub disco_total: u64, // GB totales en C:
}

#[cfg(windows)]
fn leer() -> InfoPC {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut info = InfoPC::default();

    // Batería
    unsafe {
        let mut st = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut st).is_ok() {
            info.bateria = if st.BatteryLifePercent == 255 {
                -1
            } else {
                st.BatteryLifePercent as i32
            };
            info.cargando = st.ACLineStatus == 1;
        }
    }

    // Disco C:
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::HSTRING;
    unsafe {
        let mut libre = 0u64;
        let mut total = 0u64;
        let path = HSTRING::from("C:\\");
        if GetDiskFreeSpaceExW(&path, Some(&mut libre), Some(&mut total), None).is_ok() {
            info.disco_libre = libre / 1_000_000_000;
            info.disco_total = total / 1_000_000_000;
        }
    }

    info
}

#[cfg(not(windows))]
fn leer() -> InfoPC {
    InfoPC::default()
}

#[tauri::command]
pub fn info_pc() -> InfoPC {
    leer()
}
