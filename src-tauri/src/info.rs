// Datos del PC para los widgets: batería y disco.

use serde::Serialize;

#[derive(Serialize, Default, Clone)]
pub struct InfoPC {
    pub bateria: i32,     // % batería, -1 si no hay (PC de escritorio)
    pub cargando: bool,   // ¿enchufado?
    pub disco_libre: u64, // GB libres en C:
    pub disco_total: u64, // GB totales en C:
    pub ram_usada: u64,   // GB de RAM en uso
    pub ram_total: u64,   // GB de RAM total
    pub ram_pct: i32,     // % de RAM en uso
    pub cpu_pct: i32,     // % de CPU en uso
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
                -1 // desconocido / sin batería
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
        if GetDiskFreeSpaceExW(
            &path,
            Some(&mut libre),
            Some(&mut total),
            None,
        )
        .is_ok()
        {
            info.disco_libre = libre / 1_000_000_000;
            info.disco_total = total / 1_000_000_000;
        }
    }

    // RAM
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            let total = mem.ullTotalPhys;
            let libre = mem.ullAvailPhys;
            let usada = total.saturating_sub(libre);
            info.ram_total = total / 1_000_000_000;
            info.ram_usada = usada / 1_000_000_000;
            info.ram_pct = mem.dwMemoryLoad as i32; // Windows ya da el %
        }
    }

    // CPU: uso en % midiendo los tiempos del sistema dos veces.
    info.cpu_pct = cpu_uso();

    info
}

// Mide el % de uso de CPU: toma los tiempos del sistema, espera 200ms,
// vuelve a tomarlos y calcula cuánto estuvo ocupada.
#[cfg(windows)]
fn cpu_uso() -> i32 {
    use windows::Win32::System::Threading::GetSystemTimes;
    use windows::Win32::Foundation::FILETIME;

    fn a_u64(f: FILETIME) -> u64 {
        ((f.dwHighDateTime as u64) << 32) | (f.dwLowDateTime as u64)
    }

    unsafe {
        let (mut i1, mut k1, mut u1) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        let (mut i2, mut k2, mut u2) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        if GetSystemTimes(Some(&mut i1), Some(&mut k1), Some(&mut u1)).is_err() {
            return 0;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        if GetSystemTimes(Some(&mut i2), Some(&mut k2), Some(&mut u2)).is_err() {
            return 0;
        }
        // idle = tiempo libre; kernel+user = tiempo total
        let idle = a_u64(i2).saturating_sub(a_u64(i1));
        let kernel = a_u64(k2).saturating_sub(a_u64(k1));
        let user = a_u64(u2).saturating_sub(a_u64(u1));
        let total = kernel + user; // kernel ya incluye idle
        if total == 0 {
            return 0;
        }
        let usado = total.saturating_sub(idle);
        ((usado as f64 / total as f64) * 100.0).round() as i32
    }
}

#[cfg(not(windows))]
fn cpu_uso() -> i32 { 0 }

#[cfg(not(windows))]
fn leer() -> InfoPC {
    InfoPC::default()
}

#[tauri::command]
pub fn info_pc() -> InfoPC {
    leer()
}
