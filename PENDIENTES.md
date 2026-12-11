# MiNotch — Lista de funciones (hoja de ruta)

App propia tipo "Dynamic Island / notch" para Windows.
Hecha en Rust + Tauri. Usa poca RAM (~35 MB en dev).

## ✅ Hecho
- Isla negra pegada arriba (notch), crece suave al pasar el mouse.
- Fondo translúcido con desenfoque (ajustable).
- Barra de iconos finos de línea.
- Botón de cerrar (X).
- **Música**: nombre, artista, carátula, barra de avance, botones anterior/pausa/siguiente.
  Lee la música del sistema (Windows SMTC). Corre en hilo aparte para no cerrarse.

## ✅ Hecho (segunda tanda)
- **Reloj + clima** con ciudad FIJA (Open-Meteo, sin usar ubicación real).
  Iconos de clima corregidos (códigos WMO reales).
- **Calendario** del mes bajo el reloj/clima, con hoy marcado y cambiar de mes.
- **Controles rápidos**: volumen (+/−/mute), brillo, botones Wi-Fi y Bluetooth
  (abren el ajuste de Windows).
- **Cambiar ventana**: botón Win+Tab (vista de tareas). ✔ funciona.

## ✅ Hecho (tercera tanda)
- **Portapapeles**: guarda los últimos 30 textos/enlaces que copias.
  Clic = volver a copiar. Botón borrar todo. (Solo en memoria.)
- **Estante de archivos**: arrastra archivos a la isla; clic = abrir,
  la X = quitar, botón vaciar. (Guarda la ruta, no copia el archivo.)

## ✅ Hecho (cuarta tanda)
- **Arreglo zonas muertas**: la ventana deja pasar los clics al escritorio
  donde no está la isla (setIgnoreCursorEvents según el mouse).
- **Botón PIN**: fija la isla abierta para poder arrastrar archivos sin que se cierre.
- **Arrastrar archivos**: al arrastrar algo encima, la isla se abre sola y
  muestra el estante para soltar.
- **Alto automático**: la isla se ajusta al tamaño de cada pestaña (ya no queda
  espacio vacío en las pestañas chicas).
- **Sitios web (cajón web)**: guarda sitios favoritos (se graban en disco),
  clic los abre en el navegador, la X los quita.
- **Widgets del PC**: batería (% y si carga) y disco C: (libre/total con barra).

## ✅ Hecho (quinta tanda)
- **Tareas (to-do)**: agregar, marcar hecha, borrar. Se guardan en disco.
- **Recordatorios**: texto + fecha/hora. Avisa cuando llega (notificación + sonido).
  Se guardan en disco.
- **Silenciar micrófono**: botón grande (verde activo / rojo silenciado) y
  atajo global **Ctrl+Alt+M** que funciona en cualquier app. El icono de la
  barra se pone rojo cuando está silenciado.

## ✅ Hecho (sexta tanda)
- **Controles nuevos**: botones Luz nocturna, Enfoque y Modo de energía
  (abren el ajuste de Windows, como Wi-Fi/Bluetooth).

## ✅ Hecho (séptima tanda, 11 dic)
- **Arreglado el parpadeo** al acercar el mouse por la izquierda (pausa de
  180ms antes de cerrar; no abre/cierra de más).
- **Arreglados los iconos fantasma** al cerrar: primero se oculta el
  contenido, después se achica la ventana (250ms).
- **Arreglada la barra translúcida que sobresalía**: la isla ahora llena el
  100% de la ventana (antes la isla era más chica que la ventana).
- **Arreglado el "pegado"**: mismo fix del parpadeo.
- **Música con FOTO del álbum de fondo** (borrosa y oscura), en vez de leer el
  color. Más simple y fluido, como pidió Diego con su imagen de referencia.

## ✅ Hecho (octava tanda)
- **Portapapeles y estante ahora se GUARDAN en disco**: ya no se borran al
  cerrar. Archivos: `portapapeles.json` y `estante.json` en
  `%APPDATA%\com.diego.minotch`.

## ✅ Hecho (novena tanda)
- **Portapapeles con IMÁGENES**: ahora guarda también imágenes copiadas
  (miniatura PNG, máx 200px de ancho). Se ven en la lista con su miniatura.
  Texto y enlaces siguen igual.
- **Recordatorios con REPETIR**: una vez / cada día / cada semana / cada mes.
  Se reprograma solo. Icono 🔁 en los que se repiten.
- **Recordatorios con POSPONER**: cuando llega el aviso, sale una tarjeta con
  "Posponer 10 min" y "Listo".

## ✅ Hecho (décima tanda, 11 dic)
- **CPU y RAM** en el panel de widgets (junto a batería y disco). Con barras
  de color. Se actualiza cada 2s mientras el panel está abierto.
- **Panel de Configuración** (icono engranaje):
  - Temas de color: Negro, Grafito, Azul, Lavanda. Se guarda.
  - Posición: Arriba centro, Izquierda, Derecha. Se guarda y la isla se mueve.
- **Animación al cambiar de pestaña**: desliza desde el lado con un pequeño
  desenfoque (más vistoso).
- Barra de juego → reemplazada por CPU/RAM en widgets (más simple, lo pidió Diego).

## ✅ Hecho (tanda 11)
- **Clic en imagen del portapapeles abre Win+V** (historial de Windows, que sí
  pega imágenes). Nota: Windows debe tener el historial activado; si no, Win+V
  ofrece activarlo.

## ✅ Hecho (tanda 12, 11 dic)
- **Nombre cambiado a "winotch"** (antes minotch): en package.json,
  tauri.conf.json, Cargo.toml, main.rs. Identificador com.diego.winotch.
- **BUILD FINAL hecha** (release):
  - App: `winotch.exe` = 6.5 MB
  - Instalador MSI = 3.15 MB
  - Instalador setup (NSIS) = 2.26 MB
  - Ubicación: `src-tauri\target\release\` y `...\bundle\`
- **Repo Git iniciado** y primer commit hecho (46 archivos, 0.4 MB; target y
  node_modules quedan FUERA por el .gitignore). Identidad: Ryodan88.

## ✅ Hecho (tanda 13)
- **Subido a GitHub**: https://github.com/Ryodan88/winotch
  Rama main. Respaldo en la nube listo. (Solo código, 0.4 MB; sin target.)

## ✅ Hecho (tanda 14) — ARREGLO versión instalada
Problema: la app INSTALADA (release) se abría lageada, no cambiaba de pestaña
y mostraba bordes oscuros. En dev funcionaba.
Causa: el main.js leía `window.__TAURI__` en la primera línea; en release ese
objeto a veces aún no existía y TODO el script se rompía.
Arreglo:
- `main.js` ahora accede a Tauri con funciones (tauri(), getCurrentWindow(),
  invoke()) y espera con `cuandoTauriListo()` antes de arrancar.
- La ventana arranca CHICA (220x34) e INVISIBLE; Rust la muestra (win.show())
  recién tras posicionarla -> sin parpadeo de bordes.
- Nuevo permiso: core:window:allow-show.
- Rebuild release hecha y subida a GitHub (commit ff9f1a7).
- Instalador NUEVO copiado a Descargas (reinstalar encima).

## ✅ Hecho (tanda 15) — CAUSA REAL del fallo en release
Dos hallazgos:
1. La app instalada era la VIEJA (reinstalar encima no reemplazó el .exe).
   -> Hay que DESINSTALAR antes de reinstalar.
2. El index.html cargaba el script como `type="module"` con `src="/main.js"`
   (barra inicial). En release eso falla callado y el JS no corre -> no cambia
   de pestaña, bordes, lag. Arreglado: `<script src="main.js" defer>` sin module
   y sin barra.
Además: activada la feature `devtools` de tauri para poder inspeccionar la app
instalada (clic derecho -> Inspeccionar / F12) si hace falta ver errores.
Commit c3a9f66. Instalador nuevo en Descargas.

## ✅ Hecho (tanda 16) — CAUSA REAL encontrada
La consola de la app instalada estaba LIMPIA (sin errores): el JS corría bien.
El problema era la ventana: tenía `"focus": false`, y en release eso impide
que reciba clics y hover -> se ve pero no cambia de pestaña, parece lageada.
Arreglo: quitado `focus: false`, quitado `visible: false`, `resizable: true`.
Commit 83d2ad5. Instalador nuevo en Descargas.

Nota: "no me deja desinstalar/borrar" = la app sigue CORRIENDO. Hay que cerrarla
del todo (clic en la X de la isla, o Administrador de tareas -> winotch -> Finalizar)
antes de desinstalar o reinstalar.

## 🔜 Siguientes (pendientes)
- [ ] Diego: cerrar winotch, desinstalar, instalar el nuevo de Descargas, probar.
- [ ] **Mover la isla con el mouse** (arrastrar). (Diego: no urgente.)
- [ ] Ya se puede borrar `target` para liberar ~18 GB (se regenera al compilar).

## ❌ Descartadas por Diego
- Hora mundial.
- Chat del stream (Twitch/YouTube) + REC de OBS.
- Estante → enviar al teléfono.
- Avisos / notificaciones de Windows.

## 💡 Idea propia de Diego (NO está en NotchPixel)
- [x] ~~Botón Win+Tab~~ hecho (vista de tareas).
- [ ] Alt+Tab por software NO funciona en Windows (bloqueado por seguridad del SO). Quitado.

## 📋 Resto de funciones de NotchPixel (referencia, por si algún día)
- Liquid Glass (vidrio en vivo, varios temas).
- PC Deck: usar el teléfono como trackpad / mando de música / lanzador.
- Barra de tareas alternativa (notch abajo con Inicio, apps, reloj).
- Archivos al teléfono (por Wi-Fi, con código QR).
- Barra de juego (FPS, CPU, GPU, RAM, temperaturas sobre juegos).
- Tecla para silenciar micro (Ctrl+Alt+M en todas las apps).
- Recordatorios (crear, posponer, hecho, se repiten).
- Agentes de IA (ver qué hace Claude Code, Codex, etc.).
- Letras de canciones sincronizadas.

## ⚠️ Pendiente técnico
- Zen (navegador Firefox) a veces NO avisa a Windows qué suena.
  Arreglo: en `about:config` poner `media.hardwaremediakeys.enabled` en `true`.
  Spotify app y Chrome/Edge sí funcionan directo.
- Optimizar RAM al final (build release, quitar cosas de desarrollo).

---

## 📌 DÓNDE QUEDAMOS (10 dic 2026, noche)
App MiNotch funcionando bien. Todo compila y abre (~44 MB de RAM en dev).
Carpeta del proyecto: `C:\Users\diego\.kiro\crew\workspace\minotch`
Abrir la app: doble clic en `abrir-minotch.bat`.

Funciones listas: isla notch translúcida que crece suave, música (con color
del álbum), reloj+clima (ciudad fija)+calendario, controles (volumen, brillo,
Wi-Fi, Bluetooth, luz nocturna, enfoque, energía), cambiar ventana (Win+Tab),
portapapeles, estante de archivos (arrastrar), sitios web, widgets (batería/
disco), tareas, recordatorios, silenciar micro (Ctrl+Alt+M).

PRÓXIMO al retomar: que portapapeles y estante NO se borren al cerrar.

Tamaño del .exe debug: 18.8 MB. Falta hacer el build RELEASE para el tamaño real
(estimado 6-10 MB) y optimizar RAM.

Carpeta `src-tauri/target` = basura de compilado (~18 GB). Se puede borrar;
se regenera sola (la 1ª compilación siguiente tarda más). NO es la app.
