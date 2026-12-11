// Silenciar / activar el micrófono (entrada de audio por defecto de Windows).
// Usa Core Audio. Cada llamada corre en su propio hilo con COM, para no
// arriesgar la app.

#[cfg(windows)]
mod win {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };
    use windows::core::GUID;

    // Devuelve el control de volumen del micrófono por defecto.
    unsafe fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
        unsafe {
            let enumer: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            // eCapture = entrada (micrófono)
            let dispositivo = enumer.GetDefaultAudioEndpoint(eCapture, eConsole)?;
            let vol: IAudioEndpointVolume = dispositivo.Activate(CLSCTX_ALL, None)?;
            Ok(vol)
        }
    }

    fn en_hilo<F, R>(f: F) -> R
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static + Default,
    {
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            f()
        })
        .join()
        .unwrap_or_default()
    }

    // Cambia el silencio: si está silenciado lo activa y viceversa.
    // Devuelve el nuevo estado: true = silenciado.
    pub fn toggle() -> bool {
        en_hilo(|| unsafe {
            if let Ok(vol) = endpoint() {
                let nulo = GUID::zeroed();
                let silenciado = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                let nuevo = !silenciado;
                let _ = vol.SetMute(nuevo, &nulo);
                return nuevo;
            }
            false
        })
    }

    // Lee si el micrófono está silenciado ahora.
    pub fn esta_silenciado() -> bool {
        en_hilo(|| unsafe {
            if let Ok(vol) = endpoint() {
                return vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            }
            false
        })
    }
}

#[cfg(not(windows))]
mod win {
    pub fn toggle() -> bool { false }
    pub fn esta_silenciado() -> bool { false }
}

#[tauri::command]
pub fn micro_toggle() -> bool {
    win::toggle()
}

#[tauri::command]
pub fn micro_estado() -> bool {
    win::esta_silenciado()
}
