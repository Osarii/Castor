/* ============================================================
   Castor · Invitación discreta a instalar la PWA
   - Android / Chrome: beforeinstallprompt con botón «Instalar».
   - iPhone / Safari: ayuda breve «Toca Compartir y luego Añadir
     a pantalla de inicio» si no está instalada.
   - Puede descartarse y no vuelve a salir.
   ============================================================ */
const CLAVE_DESCARTE = 'castor-empresario-instalar-descartado';

function yaDescartado() {
  try {
    return localStorage.getItem(CLAVE_DESCARTE) === '1';
  } catch {
    return false;
  }
}

function marcarDescartado() {
  try {
    localStorage.setItem(CLAVE_DESCARTE, '1');
  } catch {
    // Sin acceso a localStorage: solo se oculta en esta sesión.
  }
}

function estaInstalada() {
  const standaloneMedia = window.matchMedia && window.matchMedia('(display-mode: standalone)').matches;
  const standaloneIos = window.navigator.standalone === true;
  return Boolean(standaloneMedia || standaloneIos);
}

function esSafariIos() {
  const ua = navigator.userAgent || '';
  const esIos = /iPhone|iPad|iPod/i.test(ua) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  if (!esIos) return false;
  const esOtroNavegador = /CriOS|FxiOS|EdgiOS|OPiOS/i.test(ua);
  return !esOtroNavegador;
}

/**
 * Inicializa el aviso discreto de instalación.
 * @param {{
 *   caja: HTMLElement,
 *   texto: HTMLElement,
 *   btnInstalar: HTMLButtonElement,
 *   btnCerrar: HTMLButtonElement
 * }} ui
 */
export function iniciarInstalacion(ui) {
  if (!ui.caja || estaInstalada() || yaDescartado()) return;

  let eventoDiferido = null;

  function ocultar(permanente) {
    ui.caja.hidden = true;
    if (permanente) marcarDescartado();
  }

  ui.btnCerrar.addEventListener('click', () => ocultar(true));

  window.addEventListener('beforeinstallprompt', (event) => {
    event.preventDefault();
    if (yaDescartado() || estaInstalada()) return;
    eventoDiferido = event;
    ui.texto.textContent = 'Instala Castor en tu inicio para abrirla más rápido.';
    ui.btnInstalar.hidden = false;
    ui.btnCerrar.textContent = 'Ahora no';
    ui.caja.hidden = false;
  });

  ui.btnInstalar.addEventListener('click', async () => {
    if (!eventoDiferido) return;
    ui.btnInstalar.disabled = true;
    try {
      await eventoDiferido.prompt();
      const resultado = await eventoDiferido.userChoice;
      if (resultado && resultado.outcome === 'accepted') {
        ocultar(true);
      } else {
        ui.btnInstalar.disabled = false;
      }
    } catch {
      ui.btnInstalar.disabled = false;
    }
    eventoDiferido = null;
  });

  window.addEventListener('appinstalled', () => ocultar(true));

  if (esSafariIos()) {
    ui.texto.textContent = 'En iPhone: toca Compartir y luego Añadir a pantalla de inicio.';
    ui.btnInstalar.hidden = true;
    ui.btnCerrar.textContent = 'Entendido';
    ui.caja.hidden = false;
  }
}
