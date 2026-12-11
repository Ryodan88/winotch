// Lógica de la isla.
// Acceso seguro a Tauri. En la versión instalada (release), a veces este
// script corre antes de que window.__TAURI__ exista. Si lo leemos directo en
// la primera línea y aún no está, TODO el script se rompe (no cambia de
// pestaña, no ajusta la ventana). Por eso usamos funciones que lo leen
// cuando ya está listo.
function tauri() { return window.__TAURI__; }
function getCurrentWindow() { return tauri().window.getCurrentWindow(); }
async function invoke(cmd, args) { return tauri().core.invoke(cmd, args); }

// ---------- utilidades ----------
function tiempo(s) {
  if (!s || s < 0 || !isFinite(s)) return "0:00";
  const m = Math.floor(s / 60);
  const seg = Math.floor(s % 60);
  return m + ":" + String(seg).padStart(2, "0");
}

// icono del clima según el código WMO de Open-Meteo.
// Códigos reales: 0 despejado; 1-3 nubes; 45/48 niebla;
// 51-57 llovizna; 61-67 lluvia; 71-77 nieve; 80-82 chubascos;
// 85-86 chubascos de nieve; 95-99 tormenta.
function iconoClima(code) {
  if (code === 0) return "☀️";          // despejado
  if (code === 1) return "🌤️";          // mayormente despejado
  if (code === 2) return "⛅";           // parcialmente nublado
  if (code === 3) return "☁️";           // nublado
  if (code === 45 || code === 48) return "🌫️"; // niebla
  if (code >= 51 && code <= 57) return "🌦️";   // llovizna
  if (code >= 61 && code <= 67) return "🌧️";   // lluvia
  if (code >= 71 && code <= 77) return "🌨️";   // nieve
  if (code >= 80 && code <= 82) return "🌦️";   // chubascos
  if (code === 85 || code === 86) return "❄️";  // chubascos de nieve
  if (code >= 95) return "⛈️";           // tormenta
  return "⛅";                            // por si acaso
}

// ---------- MÚSICA ----------
let ultimaCaratula = ""; // para no repintar el fondo cada segundo

// Pone la MISMA foto del álbum de fondo, borrosa y con transparencia.
// Más simple y fluido que leer el color: no calcula nada.
function ponerFondoAlbum(dataUrl) {
  const fondo = document.getElementById("mus-fondo");
  if (!fondo) return;
  fondo.style.backgroundImage = "url('" + dataUrl + "')";
  fondo.classList.add("visible");
}
function limpiarFondoAlbum() {
  const fondo = document.getElementById("mus-fondo");
  if (!fondo) return;
  fondo.style.backgroundImage = "";
  fondo.classList.remove("visible");
}

async function refrescarMusica() {
  let np;
  try { np = await invoke("now_playing"); } catch (e) { return; }

  const g = (id) => document.getElementById(id);
  const titulo = g("mus-titulo"), artista = g("mus-artista"), caratula = g("mus-caratula");
  const prog = g("mus-progreso"), posEl = g("mus-pos"), durEl = g("mus-dur");
  const icPlay = g("ic-play"), icPause = g("ic-pause");

  if (!np.has_session) {
    titulo.textContent = "Nada sonando";
    artista.textContent = "—";
    caratula.removeAttribute("src");
    prog.style.width = "0%";
    posEl.textContent = "0:00"; durEl.textContent = "0:00";
    icPlay.style.display = ""; icPause.style.display = "none";
    if (ultimaCaratula) { limpiarFondoAlbum(); ultimaCaratula = ""; }
    return;
  }
  titulo.textContent = np.title || "Sin título";
  artista.textContent = np.artist || "—";
  if (np.thumb) {
    caratula.src = np.thumb;
    // solo repintar el fondo si la carátula cambió
    if (np.thumb !== ultimaCaratula) {
      ultimaCaratula = np.thumb;
      ponerFondoAlbum(np.thumb);
    }
  } else {
    caratula.removeAttribute("src");
    if (ultimaCaratula) { limpiarFondoAlbum(); ultimaCaratula = ""; }
  }
  if (np.playing) { icPlay.style.display = "none"; icPause.style.display = ""; }
  else { icPlay.style.display = ""; icPause.style.display = "none"; }
  posEl.textContent = tiempo(np.pos);
  durEl.textContent = tiempo(np.dur);
  prog.style.width = (np.dur > 0 ? Math.min(100, (np.pos / np.dur) * 100) : 0) + "%";
}

// ---------- RELOJ ----------
function refrescarReloj() {
  const ahora = new Date();
  const hh = String(ahora.getHours()).padStart(2, "0");
  const mm = String(ahora.getMinutes()).padStart(2, "0");
  document.getElementById("hora").textContent = hh + ":" + mm;
  const opt = { weekday: "long", day: "numeric", month: "long" };
  document.getElementById("fecha").textContent = ahora.toLocaleDateString("es-ES", opt);
}

// ---------- CLIMA ----------
function pintarClima(c) {
  const temp = document.getElementById("clima-temp");
  const ciudad = document.getElementById("clima-ciudad");
  const icono = document.getElementById("clima-icono");
  const maxmin = document.getElementById("clima-maxmin");
  if (!c || !c.ok) {
    temp.textContent = "—";
    ciudad.textContent = "Sin ciudad";
    maxmin.textContent = "";
    icono.textContent = "⛅";
    return;
  }
  temp.textContent = Math.round(c.temp) + "°";
  ciudad.textContent = c.ciudad;
  icono.textContent = iconoClima(c.codigo);
  maxmin.textContent = "máx " + Math.round(c.max) + "°  mín " + Math.round(c.min) + "°";
}

async function cargarClima() {
  try { pintarClima(await invoke("clima")); } catch (e) {}
}

async function fijarCiudad() {
  const input = document.getElementById("ciudad-input");
  const nombre = input.value.trim();
  if (!nombre) return;
  document.getElementById("clima-ciudad").textContent = "Buscando…";
  try {
    const c = await invoke("fijar_ciudad", { nombre });
    if (c.ok) { pintarClima(c); input.value = ""; }
    else document.getElementById("clima-ciudad").textContent = "No encontré esa ciudad";
  } catch (e) {
    document.getElementById("clima-ciudad").textContent = "Error al buscar";
  }
}

// ---------- PORTAPAPELES ----------
async function refrescarPorta() {
  let lista;
  try { lista = await invoke("porta_lista"); } catch (e) { return; }
  const cont = document.getElementById("pp-lista");
  if (!cont) return;
  if (!lista.length) {
    cont.innerHTML = '<p class="vacio">Copia texto o una imagen (Ctrl+C) y aparecerá aquí.</p>';
    return;
  }
  cont.innerHTML = "";
  for (const it of lista) {
    const div = document.createElement("div");
    div.className = "pp-item";

    if (it.tipo === "imagen") {
      // tarjeta con miniatura de la imagen
      div.innerHTML =
        '<span class="pp-tipo">🖼️</span>' +
        '<img class="pp-img" alt="imagen" />' +
        '<span class="pp-texto pp-img-lbl">Imagen · clic abre Win+V</span>' +
        '<span class="pp-copiado">copiado ✓</span>';
      div.querySelector(".pp-img").src = it.imagen;
      // clic en una imagen: abre Win+V (historial de Windows) para pegarla
      div.addEventListener("click", async () => {
        await invoke("abrir_win_v");
        div.classList.add("ok");
        setTimeout(() => div.classList.remove("ok"), 1200);
      });
    } else {
      // texto o enlace
      const icono = it.tipo === "enlace" ? "🔗" : "📄";
      div.innerHTML =
        '<span class="pp-tipo">' + icono + "</span>" +
        '<span class="pp-texto"></span>' +
        '<span class="pp-copiado">copiado ✓</span>';
      div.querySelector(".pp-texto").textContent = it.texto;
      div.addEventListener("click", async () => {
        await invoke("porta_copiar", { texto: it.texto });
        div.classList.add("ok");
        setTimeout(() => div.classList.remove("ok"), 1200);
      });
    }
    cont.appendChild(div);
  }
}

// ---------- ESTANTE ----------
function iconoArchivo(ext) {
  if (["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"].includes(ext)) return "🖼️";
  if (["mp4", "mov", "avi", "mkv", "webm"].includes(ext)) return "🎬";
  if (["mp3", "wav", "flac", "ogg", "m4a"].includes(ext)) return "🎵";
  if (ext === "pdf") return "📕";
  if (["zip", "rar", "7z"].includes(ext)) return "🗜️";
  if (["doc", "docx", "txt", "md"].includes(ext)) return "📝";
  return "📄";
}
async function refrescarEstante() {
  let lista;
  try { lista = await invoke("estante_lista"); } catch (e) { return; }
  const grid = document.getElementById("est-grid");
  const conteo = document.getElementById("est-conteo");
  if (!grid) return;
  if (conteo) conteo.textContent = lista.length;
  if (!lista.length) {
    grid.innerHTML = '<p class="vacio">Arrastra archivos aquí para guardarlos.</p>';
    return;
  }
  grid.innerHTML = "";
  for (const a of lista) {
    const card = document.createElement("div");
    card.className = "est-card";
    card.title = a.ruta;
    card.innerHTML =
      '<div class="est-x">×</div>' +
      '<div class="est-ic">' + iconoArchivo(a.ext) + "</div>" +
      '<div class="est-nom"></div>';
    card.querySelector(".est-nom").textContent = a.nombre;
    // clic: abrir el archivo
    card.addEventListener("click", (e) => {
      if (e.target.classList.contains("est-x")) return;
      invoke("estante_abrir", { ruta: a.ruta });
    });
    // clic en la x: quitar del estante
    card.querySelector(".est-x").addEventListener("click", async (e) => {
      e.stopPropagation();
      await invoke("estante_quitar", { ruta: a.ruta });
      refrescarEstante();
    });
    grid.appendChild(card);
  }
}

// ---------- TAREAS ----------
function pintarTareas(lista) {
  const cont = document.getElementById("tareas-lista");
  if (!cont) return;
  cont.innerHTML = "";
  if (!lista.length) {
    cont.innerHTML = '<p class="vacio" style="margin-top:10px">Sin tareas.</p>';
    return;
  }
  for (const t of lista) {
    const div = document.createElement("div");
    div.className = "tr-item" + (t.hecha ? " hecha" : "");
    div.innerHTML =
      '<div class="tr-check' + (t.hecha ? " ok" : "") + '"></div>' +
      '<span class="tr-texto"></span><span class="tr-x">×</span>';
    div.querySelector(".tr-texto").textContent = t.texto;
    div.querySelector(".tr-check").addEventListener("click", async () => {
      pintarTareas(await invoke("tarea_marcar", { id: t.id }));
    });
    div.querySelector(".tr-x").addEventListener("click", async () => {
      pintarTareas(await invoke("tarea_borrar", { id: t.id }));
    });
    cont.appendChild(div);
  }
}
async function refrescarTareas() {
  try { pintarTareas(await invoke("tareas_lista")); } catch (e) {}
}
async function agregarTarea() {
  const inp = document.getElementById("tarea-input");
  const texto = inp.value.trim();
  if (!texto) return;
  pintarTareas(await invoke("tarea_agregar", { texto }));
  inp.value = "";
}

// ---------- RECORDATORIOS ----------
function pintarRecordatorios(lista) {
  const cont = document.getElementById("rec-lista");
  if (!cont) return;
  cont.innerHTML = "";
  if (!lista.length) {
    cont.innerHTML = '<p class="vacio" style="margin-top:10px">Sin recordatorios.</p>';
    return;
  }
  // ordenar por hora
  lista.sort((a, b) => a.cuando - b.cuando);
  for (const r of lista) {
    const div = document.createElement("div");
    div.className = "tr-item";
    const fecha = new Date(r.cuando * 1000);
    const hora = fecha.toLocaleString("es-ES", {
      day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit",
    });
    const rep = r.repetir > 0 ? " 🔁" : "";
    div.innerHTML =
      '<span class="tr-texto"></span>' +
      '<span class="rec-cuando">' + hora + rep + "</span>" +
      '<span class="tr-x">×</span>';
    div.querySelector(".tr-texto").textContent = r.texto;
    div.querySelector(".tr-x").addEventListener("click", async () => {
      pintarRecordatorios(await invoke("recordatorio_borrar", { id: r.id }));
    });
    cont.appendChild(div);
  }
}
async function refrescarRecordatorios() {
  try { pintarRecordatorios(await invoke("recordatorios_lista")); } catch (e) {}
}
async function agregarRecordatorio() {
  const inp = document.getElementById("rec-input");
  const hora = document.getElementById("rec-hora");
  const repSel = document.getElementById("rec-repetir");
  const texto = inp.value.trim();
  if (!texto || !hora.value) return;
  const cuando = Math.floor(new Date(hora.value).getTime() / 1000);
  const repetir = parseInt(repSel.value, 10) || 0;
  pintarRecordatorios(await invoke("recordatorio_agregar", { texto, cuando, repetir }));
  inp.value = "";
  hora.value = "";
  repSel.value = "0";
}
// Revisa si algún recordatorio ya llegó y avisa.
async function revisarRecordatorios() {
  let lista;
  try { lista = await invoke("recordatorios_lista"); } catch (e) { return; }
  const ahora = Math.floor(Date.now() / 1000);
  for (const r of lista) {
    if (!r.avisado && r.cuando <= ahora) {
      // marca avisado (o reprograma si se repite)
      await invoke("recordatorio_avisado", { id: r.id });
      mostrarAviso(r.id, r.texto);
    }
  }
}
function mostrarAviso(id, texto) {
  abrir();
  if (window.Notification && Notification.permission === "granted") {
    new Notification("⏰ Recordatorio", { body: texto });
  }
  // sonido simple
  try {
    const a = new Audio(
      "data:audio/wav;base64,UklGRl9vT19XQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA="
    );
    a.play().catch(() => {});
  } catch (e) {}

  // tarjeta flotante dentro de la isla con botón posponer
  const prev = document.getElementById("aviso-flotante");
  if (prev) prev.remove();
  const caja = document.createElement("div");
  caja.id = "aviso-flotante";
  caja.className = "aviso";
  caja.innerHTML =
    '<div class="aviso-tit">⏰ Recordatorio</div>' +
    '<div class="aviso-txt"></div>' +
    '<div class="aviso-btns">' +
    '<button class="aviso-b" data-min="10">Posponer 10 min</button>' +
    '<button class="aviso-b listo">Listo</button>' +
    "</div>";
  caja.querySelector(".aviso-txt").textContent = texto;
  caja.querySelector(".aviso-b[data-min]").addEventListener("click", async () => {
    await invoke("recordatorio_posponer", { id, minutos: 10 });
    caja.remove();
    refrescarRecordatorios();
  });
  caja.querySelector(".aviso-b.listo").addEventListener("click", () => caja.remove());
  document.body.appendChild(caja);
  // se quita solo a los 30 segundos
  setTimeout(() => { if (caja.parentNode) caja.remove(); }, 30000);
}

// ---------- MICRÓFONO ----------
function pintarMicro(silenciado) {
  const circ = document.getElementById("mic-btn");
  const est = document.getElementById("mic-estado");
  const icoBarra = document.querySelector('.ico[data-tab="micro"]');
  if (!circ) return;
  circ.classList.toggle("mute", silenciado);
  est.textContent = silenciado ? "Micrófono silenciado" : "Micrófono activo";
  if (icoBarra) icoBarra.style.color = silenciado ? "#ff6b6b" : "";
}
async function refrescarMicro() {
  try { pintarMicro(await invoke("micro_estado")); } catch (e) {}
}
async function toggleMicro() {
  try { pintarMicro(await invoke("micro_toggle")); } catch (e) {}
}

// ---------- SITIOS WEB ----------
async function refrescarWeb() {
  let lista;
  try { lista = await invoke("web_lista"); } catch (e) { return; }
  const grid = document.getElementById("web-grid");
  if (!grid) return;
  grid.innerHTML = "";
  if (!lista.length) {
    grid.innerHTML = '<p class="vacio" style="grid-column:1/-1;margin-top:10px">Aún no hay sitios. Agrega uno abajo.</p>';
    return;
  }
  for (const s of lista) {
    const card = document.createElement("div");
    card.className = "web-card";
    card.innerHTML =
      '<div class="web-x">×</div>' +
      '<div class="web-nom"></div><div class="web-dir"></div>';
    card.querySelector(".web-nom").textContent = s.nombre;
    card.querySelector(".web-dir").textContent = s.url.replace(/^https?:\/\//, "");
    card.addEventListener("click", (e) => {
      if (e.target.classList.contains("web-x")) return;
      invoke("web_abrir", { url: s.url });
    });
    card.querySelector(".web-x").addEventListener("click", async (e) => {
      e.stopPropagation();
      await invoke("web_quitar", { url: s.url });
      refrescarWeb();
    });
    grid.appendChild(card);
  }
}
async function agregarWeb() {
  const nombre = document.getElementById("web-nombre").value.trim();
  const url = document.getElementById("web-url").value.trim();
  if (!url) return;
  await invoke("web_agregar", { nombre, url });
  document.getElementById("web-nombre").value = "";
  document.getElementById("web-url").value = "";
  refrescarWeb();
}

// ---------- WIDGETS DEL PC ----------
async function refrescarWidgets() {
  let info;
  try { info = await invoke("info_pc"); } catch (e) { return; }
  const bat = document.getElementById("wg-bateria");
  const carga = document.getElementById("wg-carga");
  const disco = document.getElementById("wg-disco");
  const bar = document.getElementById("wg-disco-bar");

  if (info.bateria < 0) {
    bat.textContent = "—";
    carga.textContent = info.cargando ? "Enchufado" : "Sin batería";
  } else {
    bat.textContent = info.bateria + "%";
    carga.textContent = info.cargando ? "⚡ Cargando" : "Con batería";
  }

  if (info.disco_total > 0) {
    disco.textContent = info.disco_libre + " GB";
    const usadoPct = ((info.disco_total - info.disco_libre) / info.disco_total) * 100;
    bar.style.width = usadoPct + "%";
    disco.title = "libres de " + info.disco_total + " GB";
  } else {
    disco.textContent = "—";
  }

  // CPU
  const cpu = document.getElementById("wg-cpu");
  const cpuBar = document.getElementById("wg-cpu-bar");
  if (cpu) { cpu.textContent = info.cpu_pct + "%"; cpuBar.style.width = info.cpu_pct + "%"; }

  // RAM
  const ram = document.getElementById("wg-ram");
  const ramBar = document.getElementById("wg-ram-bar");
  if (ram) {
    ram.textContent = info.ram_pct + "%";
    ram.title = info.ram_usada + " de " + info.ram_total + " GB";
    ramBar.style.width = info.ram_pct + "%";
  }
}

// ---------- CALENDARIO ----------
let calFecha = new Date(); // mes que se muestra

function dibujarCalendario() {
  const grid = document.getElementById("cal-grid");
  const mesLbl = document.getElementById("cal-mes");
  if (!grid) return;

  const anio = calFecha.getFullYear();
  const mes = calFecha.getMonth();

  mesLbl.textContent = calFecha.toLocaleDateString("es-ES", {
    month: "long", year: "numeric",
  });

  // primer día del mes (0=domingo). Lo paso a lunes=0.
  let primer = new Date(anio, mes, 1).getDay();
  primer = (primer + 6) % 7;
  const diasMes = new Date(anio, mes + 1, 0).getDate();

  const hoy = new Date();
  const esMesActual =
    hoy.getFullYear() === anio && hoy.getMonth() === mes;

  let html = "";
  // celdas vacías antes del día 1
  for (let i = 0; i < primer; i++) html += '<div class="cal-celda vacia">0</div>';
  // días
  for (let d = 1; d <= diasMes; d++) {
    const clase = esMesActual && d === hoy.getDate() ? "cal-celda hoy" : "cal-celda";
    html += '<div class="' + clase + '">' + d + "</div>";
  }
  grid.innerHTML = html;
}

// ---------- CONFIGURACIÓN ----------
function aplicarTema(tema) {
  const isla = document.getElementById("isla");
  isla.classList.remove("tema-negro", "tema-grafito", "tema-azul", "tema-lavanda");
  isla.classList.add("tema-" + tema);
  // marcar el botón activo
  document.querySelectorAll(".tema-b").forEach((b) => {
    b.classList.toggle("activo", b.dataset.tema === tema);
  });
}
function marcarPosicion(pos) {
  document.querySelectorAll(".pos-b").forEach((b) => {
    b.classList.toggle("activo", b.dataset.pos === pos);
  });
}
async function cargarConfig() {
  try { cfgActual = await invoke("config_leer"); } catch (e) {}
  aplicarTema(cfgActual.tema);
  marcarPosicion(cfgActual.posicion);
  // aplicar la posición guardada
  invoke("mover_isla", { posicion: cfgActual.posicion }).catch(() => {});
}
async function guardarConfig() {
  try {
    await invoke("config_guardar", { tema: cfgActual.tema, posicion: cfgActual.posicion });
  } catch (e) {}
}

// ---------- PESTAÑAS ----------
function cambiarPestana(tab) {
  document.querySelectorAll(".ico[data-tab]").forEach((b) => {
    b.classList.toggle("activo", b.dataset.tab === tab);
  });
  document.querySelectorAll(".panel").forEach((p) => {
    p.classList.toggle("activo", p.dataset.panel === tab);
  });
  if (tab === "reloj") cargarClima();
  if (tab === "porta") refrescarPorta();
  if (tab === "estante") refrescarEstante();
  if (tab === "web") refrescarWeb();
  if (tab === "widgets") refrescarWidgets();
  if (tab === "tareas") { refrescarTareas(); refrescarRecordatorios(); }
  if (tab === "micro") refrescarMicro();
  if (tab === "widgets") refrescarWidgets();
  if (tab === "config") { marcarPosicion(cfgActual.posicion); }
}

// ---------- ABRIR / CERRAR / PIN / ZONAS MUERTAS ----------
let fijada = false;      // ¿pin activo? (se queda abierta)

// Tamaños de la ventana. Cerrada = chica (solo el notch, sin zonas muertas).
// Abierta = grande. Así no hay bordes invisibles que roben clics.
const TAM_CERRADA = { w: 220, h: 34 };
const TAM_ABIERTA = { w: 600, h: 480 };

async function ventana(w, h) {
  try {
    const { LogicalSize } = tauri().window;
    await getCurrentWindow().setSize(new LogicalSize(w, h));
    // reubicar según la posición elegida (arriba / izquierda / derecha)
    await invoke("mover_isla", { posicion: cfgActual.posicion });
  } catch (e) {}
}

let timerCerrar = null;   // pausa antes de cerrar
let estaAbierta = false;  // evita abrir/cerrar de más
var cfgActual = { tema: "negro", posicion: "arriba" }; // config actual (var: existe desde el inicio)

function abrir() {
  // cancela cualquier cierre pendiente
  if (timerCerrar) { clearTimeout(timerCerrar); timerCerrar = null; }
  if (estaAbierta) return;
  estaAbierta = true;
  // 1) agranda la ventana PRIMERO, 2) muestra el contenido después
  ventana(TAM_ABIERTA.w, TAM_ABIERTA.h);
  document.getElementById("isla").classList.add("abierta");
}

function cerrar() {
  if (fijada) return; // si está fijada, no cerrar
  // pausa: si el mouse vuelve antes de 180ms, no cierra (evita parpadeo)
  if (timerCerrar) clearTimeout(timerCerrar);
  timerCerrar = setTimeout(() => {
    timerCerrar = null;
    estaAbierta = false;
    // 1) oculta el contenido PRIMERO
    document.getElementById("isla").classList.remove("abierta");
    // 2) achica la ventana DESPUÉS de que el contenido se fue (250ms)
    setTimeout(() => { if (!estaAbierta) ventana(TAM_CERRADA.w, TAM_CERRADA.h); }, 250);
  }, 180);
}

// Espera a que window.__TAURI__ esté listo (en release puede tardar un poco).
function cuandoTauriListo(cb, intentos = 50) {
  if (window.__TAURI__ && window.__TAURI__.core) { cb(); return; }
  if (intentos <= 0) { cb(); return; } // intentar igual, por si acaso
  setTimeout(() => cuandoTauriListo(cb, intentos - 1), 60);
}

// ---------- ARRANQUE ----------
window.addEventListener("DOMContentLoaded", () => {
 cuandoTauriListo(() => {
  const isla = document.getElementById("isla");

  // Abrir al pasar el mouse por encima de la isla; cerrar al salir.
  isla.addEventListener("mouseenter", abrir);
  isla.addEventListener("mouseleave", cerrar);

  // Pin: fija la isla abierta (para poder arrastrar archivos sin que se cierre).
  const pin = document.getElementById("btn-pin");
  pin.addEventListener("click", () => {
    fijada = !fijada;
    pin.classList.toggle("pin-on", fijada);
    if (fijada) abrir();
    else cerrar();
  });

  // cerrar
  document.getElementById("btn-cerrar")
    .addEventListener("click", () => getCurrentWindow().close());

  // pestañas
  document.querySelectorAll(".ico[data-tab]").forEach((b) => {
    b.addEventListener("click", () => cambiarPestana(b.dataset.tab));
  });

  // música
  document.getElementById("mus-play").addEventListener("click", async () => {
    await invoke("media_play_pause"); setTimeout(refrescarMusica, 150);
  });
  document.getElementById("mus-next").addEventListener("click", async () => {
    await invoke("media_next"); setTimeout(refrescarMusica, 250);
  });
  document.getElementById("mus-prev").addEventListener("click", async () => {
    await invoke("media_prev"); setTimeout(refrescarMusica, 250);
  });

  // controles
  document.getElementById("vol-mas").addEventListener("click", () => invoke("vol_subir"));
  document.getElementById("vol-menos").addEventListener("click", () => invoke("vol_bajar"));
  document.getElementById("vol-mute").addEventListener("click", () => invoke("vol_silencio"));
  document.getElementById("brillo-range").addEventListener("change", (e) => {
    invoke("brillo", { pct: parseInt(e.target.value, 10) });
  });
  document.getElementById("wifi-btn").addEventListener("click", () => invoke("abrir_wifi"));
  document.getElementById("bt-btn").addEventListener("click", () => invoke("abrir_bluetooth"));
  document.getElementById("noche-btn").addEventListener("click", () => invoke("abrir_luz_nocturna"));
  document.getElementById("enfoque-btn").addEventListener("click", () => invoke("abrir_enfoque"));
  document.getElementById("energia-btn").addEventListener("click", () => invoke("abrir_energia"));

  // cambiar ventana (solo Win+Tab; Alt+Tab no funciona bien enviado por software)
  document.getElementById("win-tab").addEventListener("click", () => invoke("vista_tareas"));

  // ciudad del clima
  document.getElementById("ciudad-btn").addEventListener("click", fijarCiudad);
  document.getElementById("ciudad-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") fijarCiudad();
  });

  // calendario
  document.getElementById("cal-prev").addEventListener("click", () => {
    calFecha.setMonth(calFecha.getMonth() - 1); dibujarCalendario();
  });
  document.getElementById("cal-next").addEventListener("click", () => {
    calFecha.setMonth(calFecha.getMonth() + 1); dibujarCalendario();
  });
  dibujarCalendario();

  // portapapeles
  document.getElementById("pp-borrar").addEventListener("click", async () => {
    await invoke("porta_borrar_todo"); refrescarPorta();
  });

  // estante
  document.getElementById("est-vaciar").addEventListener("click", async () => {
    await invoke("estante_vaciar"); refrescarEstante();
  });

  // sitios web
  document.getElementById("web-add").addEventListener("click", agregarWeb);
  document.getElementById("web-url").addEventListener("keydown", (e) => {
    if (e.key === "Enter") agregarWeb();
  });

  // tareas
  document.getElementById("tarea-add").addEventListener("click", agregarTarea);
  document.getElementById("tarea-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") agregarTarea();
  });

  // recordatorios
  document.getElementById("rec-add").addEventListener("click", agregarRecordatorio);

  // configuración: temas
  document.querySelectorAll(".tema-b").forEach((b) => {
    b.addEventListener("click", () => {
      cfgActual.tema = b.dataset.tema;
      aplicarTema(cfgActual.tema);
      guardarConfig();
    });
  });
  // configuración: posición
  document.querySelectorAll(".pos-b").forEach((b) => {
    b.addEventListener("click", () => {
      cfgActual.posicion = b.dataset.pos;
      marcarPosicion(cfgActual.posicion);
      invoke("mover_isla", { posicion: cfgActual.posicion }).catch(() => {});
      guardarConfig();
    });
  });

  // widgets CPU/RAM: refrescar cada 2s si el panel está abierto
  setInterval(() => {
    const p = document.querySelector('.panel[data-panel="widgets"]');
    if (p && p.classList.contains("activo")) refrescarWidgets();
  }, 2000);

  // micrófono
  document.getElementById("mic-btn").addEventListener("click", toggleMicro);
  // cuando se usa el atajo Ctrl+Alt+M, Rust avisa y actualizamos
  getCurrentWindow().listen("micro-cambio", (ev) => {
    pintarMicro(ev.payload === true);
  });

  // permiso de notificaciones para recordatorios
  if (window.Notification && Notification.permission === "default") {
    Notification.requestPermission().catch(() => {});
  }
  // refresca el estante seguido (por si llegan archivos arrastrados)
  setInterval(() => {
    const p = document.querySelector('.panel[data-panel="estante"]');
    if (p && p.classList.contains("activo")) refrescarEstante();
  }, 1500);

  // Cuando arrastran archivos ENCIMA de la isla: abrirla y mostrar el estante,
  // para que el usuario pueda soltarlos adentro.
  getCurrentWindow().onDragDropEvent((ev) => {
    const tipo = ev.payload.type;
    if (tipo === "enter" || tipo === "over") {
      abrir();
      cambiarPestana("estante");
    } else if (tipo === "drop") {
      abrir();
      cambiarPestana("estante");
      setTimeout(refrescarEstante, 300);
    } else if (tipo === "leave") {
      if (!fijada) cerrar();
    }
  }).catch(() => {});

  // ciclos
  refrescarReloj();
  setInterval(refrescarReloj, 1000);
  refrescarMusica();
  setInterval(refrescarMusica, 1000);
  cargarClima();
  setInterval(cargarClima, 10 * 60 * 1000); // clima cada 10 min

  // recordatorios: revisar cada 20 segundos si alguno ya llegó
  revisarRecordatorios();
  setInterval(revisarRecordatorios, 20 * 1000);

  // estado del micrófono al arrancar
  refrescarMicro();

  // cargar tema y posición guardados
  cargarConfig();

  // Al arrancar: ventana chica (solo el notch).
  ventana(TAM_CERRADA.w, TAM_CERRADA.h);
 }); // fin cuandoTauriListo
});
