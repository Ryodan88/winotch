// Lee y controla la música que suena en Windows.
// Usa SMTC: el servicio del sistema que conoce la canción actual
// (Spotify, YouTube, Apple Music, etc.).
//
// IMPORTANTE: cada llamada corre en su PROPIO hilo. Las operaciones
// de Windows (async) pueden colgar o fallar; si las corremos en el
// hilo principal, la app se cierra sola. En un hilo aparte, si algo
// sale mal solo se pierde esa lectura, no se cae la app.

use serde::Serialize;

#[derive(Serialize, Clone, Default)]
pub struct NowPlaying {
    pub playing: bool,      // ¿está sonando?
    pub title: String,      // nombre de la canción
    pub artist: String,     // artista
    pub thumb: String,      // carátula en base64 (data URL), o vacío
    pub has_session: bool,  // ¿hay algo de música abierto?
    pub pos: f64,           // segundos reproducidos
    pub dur: f64,           // duración total en segundos
}

#[cfg(windows)]
mod win {
    use super::NowPlaying;
    use base64::Engine;
    use std::time::Duration;
    use windows::Foundation::{AsyncStatus, IAsyncOperation, IAsyncOperationWithProgress};
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status;
    use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
    use windows::core::Result as WinResult;

    fn abort() -> windows::core::Error {
        windows::core::Error::from(windows::Win32::Foundation::E_ABORT)
    }

    // Espera una operación async de Windows SIN bloquear mal.
    // Hace sondeo cada poco con un tope de tiempo, para no colgarse.
    fn await_op<T>(op: &IAsyncOperation<T>) -> WinResult<T>
    where
        T: windows::core::RuntimeType,
    {
        for _ in 0..200 {
            // 200 * 10ms = 2s máximo
            match op.Status()? {
                AsyncStatus::Completed | AsyncStatus::Error => return op.GetResults(),
                AsyncStatus::Canceled => return Err(abort()),
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        Err(abort())
    }

    // Igual que await_op pero para operaciones CON progreso (ReadAsync).
    fn await_prog<T, P>(op: &IAsyncOperationWithProgress<T, P>) -> WinResult<T>
    where
        T: windows::core::RuntimeType,
        P: windows::core::RuntimeType,
    {
        for _ in 0..200 {
            match op.Status()? {
                AsyncStatus::Completed | AsyncStatus::Error => return op.GetResults(),
                AsyncStatus::Canceled => return Err(abort()),
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        Err(abort())
    }

    fn manager() -> WinResult<Manager> {
        await_op(&Manager::RequestAsync()?)
    }

    fn leer() -> NowPlaying {
        let mut np = NowPlaying::default();
        let mgr = match manager() {
            Ok(m) => m,
            Err(_) => return np,
        };
        let session = match mgr.GetCurrentSession() {
            Ok(s) => s,
            Err(_) => return np, // no hay música -> np vacío, has_session=false
        };
        np.has_session = true;

        if let Ok(info) = session.GetPlaybackInfo() {
            if let Ok(status) = info.PlaybackStatus() {
                np.playing = status == Status::Playing;
            }
        }

        if let Ok(props) = session
            .TryGetMediaPropertiesAsync()
            .and_then(|op| await_op(&op))
        {
            if let Ok(t) = props.Title() {
                np.title = t.to_string();
            }
            if let Ok(a) = props.Artist() {
                np.artist = a.to_string();
            }
            if let Ok(thumb_ref) = props.Thumbnail() {
                if let Ok(data) = read_thumbnail(&thumb_ref) {
                    let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                    np.thumb = format!("data:image/png;base64,{}", b64);
                }
            }
        }

        if let Ok(tl) = session.GetTimelineProperties() {
            if let Ok(pos) = tl.Position() {
                np.pos = pos.Duration as f64 / 1e7;
            }
            if let Ok(end) = tl.EndTime() {
                np.dur = end.Duration as f64 / 1e7;
            }
        }

        np
    }

    fn read_thumbnail(
        reference: &windows::Storage::Streams::IRandomAccessStreamReference,
    ) -> WinResult<Vec<u8>> {
        let stream = await_op(&reference.OpenReadAsync()?)?;
        let size = stream.Size()? as u32;
        if size == 0 || size > 8_000_000 {
            return Err(abort());
        }
        let buffer = Buffer::Create(size)?;
        let read = await_prog(&stream.ReadAsync(&buffer, size, InputStreamOptions::None)?)?;
        let reader = DataReader::FromBuffer(&read)?;
        let len = read.Length()? as usize;
        let mut bytes = vec![0u8; len];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    }

    // Cada acción corre en su propio hilo con su apartamento COM.
    fn en_hilo<F, R>(f: F) -> R
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static + Default,
    {
        let handle = std::thread::spawn(move || {
            // Inicializa COM para este hilo (necesario para WinRT).
            unsafe {
                let _ = windows::Win32::System::Com::CoInitializeEx(
                    None,
                    windows::Win32::System::Com::COINIT_MULTITHREADED,
                );
            }
            f()
        });
        handle.join().unwrap_or_default()
    }

    pub fn now_playing() -> NowPlaying {
        en_hilo(leer)
    }

    pub fn play_pause() {
        en_hilo(|| {
            if let Ok(mgr) = manager() {
                if let Ok(s) = mgr.GetCurrentSession() {
                    if let Ok(op) = s.TryTogglePlayPauseAsync() {
                        let _ = await_op(&op);
                    }
                }
            }
        });
    }
    pub fn next() {
        en_hilo(|| {
            if let Ok(mgr) = manager() {
                if let Ok(s) = mgr.GetCurrentSession() {
                    if let Ok(op) = s.TrySkipNextAsync() {
                        let _ = await_op(&op);
                    }
                }
            }
        });
    }
    pub fn prev() {
        en_hilo(|| {
            if let Ok(mgr) = manager() {
                if let Ok(s) = mgr.GetCurrentSession() {
                    if let Ok(op) = s.TrySkipPreviousAsync() {
                        let _ = await_op(&op);
                    }
                }
            }
        });
    }
}

// Si no es Windows, devolvemos vacío (por ahora solo Windows).
#[cfg(not(windows))]
mod win {
    use super::NowPlaying;
    pub fn now_playing() -> NowPlaying {
        NowPlaying::default()
    }
    pub fn play_pause() {}
    pub fn next() {}
    pub fn prev() {}
}

// Comandos que el frontend (la isla) puede llamar.
#[tauri::command]
pub fn now_playing() -> NowPlaying {
    win::now_playing()
}

#[tauri::command]
pub fn media_play_pause() {
    win::play_pause()
}

#[tauri::command]
pub fn media_next() {
    win::next()
}

#[tauri::command]
pub fn media_prev() {
    win::prev()
}
