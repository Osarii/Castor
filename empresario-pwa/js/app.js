/* ============================================================
   Castor · Experiencia del empresario (PWA de 4 pantallas)
   ============================================================ */
import { enviarTrabajo } from './api.js';
import { iniciarGrabador } from './grabacion.js';
import { iniciarInstalacion } from './instalar.js';

const $ = (id) => document.getElementById(id);

const PASOS = [
  { id: 1, corto: 'Audio', titulo: '1 · Cuéntanos tu problema' },
  { id: 2, corto: 'Resumen', titulo: '2 · Confirma el resumen' },
  { id: 3, corto: 'Publicar', titulo: '3 · Presupuesto y publicar' },
  { id: 4, corto: 'Estado', titulo: '4 · Estado de tu trabajo' },
];

const CLAVE_TEMA = 'castor-empresario-tema';
let actual = 1;

function pintarPasos() {
  $('paso-txt').textContent = 'Paso ' + actual + ' de ' + PASOS.length;
  $('pasos').innerHTML = PASOS.map((p) => {
    const cls = p.id < actual ? 'hecho' : p.id === actual ? 'act' : '';
    const cur = p.id === actual ? ' aria-current="step"' : '';
    const num = p.id < actual ? '✓' : String(p.id);
    return (
      '<li class="paso ' +
      cls +
      '"' +
      cur +
      '><span class="n">' +
      num +
      '</span><span class="lbl">' +
      p.corto +
      '</span></li>'
    );
  }).join('');
}

function ir(n) {
  actual = Math.max(1, Math.min(PASOS.length, n));
  for (let i = 1; i <= PASOS.length; i++) {
    $('e' + i).hidden = i !== actual;
  }
  pintarPasos();
  window.scrollTo({ top: 0, behavior: 'auto' });
}

const grabador = iniciarGrabador({
  onda: $('onda'),
  tiempo: $('tiempo'),
  btnRec: $('rec'),
  recIco: $('rec-ico'),
  ayuda: $('ayuda'),
  avisoError: $('aviso-mic'),
  btnSiguiente: $('ir-resumen'),
});

document.querySelectorAll('[data-ir]').forEach((el) => {
  el.addEventListener('click', () => {
    const destino = Number(el.dataset.ir);
    if (destino === 1 && actual === 4) {
      grabador.limpiarBorrador();
    }
    ir(destino);
  });
});

$('ir-resumen').addEventListener('click', async () => {
  await grabador.detenerSiActivo();
  ir(2);
});

/* Publicación simulada mediante api.js */
const btnPublicar = $('btn-publicar');
btnPublicar.addEventListener('click', async () => {
  if (btnPublicar.disabled) return;
  btnPublicar.disabled = true;
  btnPublicar.textContent = 'Publicando…';

  const borrador = grabador.obtenerBorrador();
  try {
    const res = await enviarTrabajo({
      resumen: $('texto-resumen').textContent.trim(),
      presupuestoMin: 900,
      presupuestoMax: 1400,
      duracionSeg: borrador ? borrador.duracionSeg : 0,
      mimeType: borrador ? borrador.mimeType : '',
      tieneAudio: Boolean(borrador),
    });
    $('estado-chip').textContent = res.estado;
    $('estado-vieron').textContent = res.consultoresVieron + ' consultores verificados';
    $('estado-consultor').textContent = res.consultorAsignado;
    $('estado-hito').textContent = res.hitoActual;
    await grabador.limpiarBorrador();
    ir(4);
  } finally {
    btnPublicar.disabled = false;
    btnPublicar.textContent = 'Publicar';
  }
});

/* Índice de pantallas (dialog nativo con light-dismiss y fallback para Safari) */
const dlg = $('dlg-indice');
$('abrir-indice').addEventListener('click', () => {
  $('indice-lista').innerHTML = PASOS.map((p) => {
    const cur = p.id === actual ? ' aria-current="page"' : '';
    return '<li><button type="button" data-salto="' + p.id + '"' + cur + '>' + p.titulo + '</button></li>';
  }).join('');
  $('indice-lista')
    .querySelectorAll('button')
    .forEach((b) => {
      b.addEventListener('click', () => {
        dlg.close();
        ir(Number(b.dataset.salto));
      });
    });
  dlg.showModal();
});
$('cerrar-indice').addEventListener('click', () => dlg.close());

if (!('closedBy' in HTMLDialogElement.prototype)) {
  dlg.addEventListener('click', (event) => {
    if (event.target !== dlg) return;
    const rect = dlg.getBoundingClientRect();
    const dentro =
      rect.top <= event.clientY &&
      event.clientY <= rect.top + rect.height &&
      rect.left <= event.clientX &&
      event.clientX <= rect.left + rect.width;
    if (!dentro) dlg.close();
  });
}

/* Alternador de tema (claro / oscuro, sincronizado entre pestañas) */
const metaTema = document.querySelector('meta[name="color-scheme"]');
const mqOscuro = window.matchMedia('(prefers-color-scheme: dark)');

$('btn-tema').addEventListener('click', () => {
  const actualTema =
    metaTema.content === 'dark' || metaTema.content === 'light'
      ? metaTema.content
      : mqOscuro.matches
        ? 'dark'
        : 'light';
  const destino = actualTema === 'dark' ? 'light' : 'dark';
  const sys = mqOscuro.matches ? 'dark' : 'light';
  if (destino === sys) {
    try {
      localStorage.removeItem(CLAVE_TEMA);
    } catch {
      // Ignorar si el almacenamiento está bloqueado.
    }
    metaTema.content = 'light dark';
  } else {
    try {
      localStorage.setItem(CLAVE_TEMA, destino);
    } catch {
      // Aplicar tema en memoria aunque no se pueda persistir.
    }
    metaTema.content = destino;
  }
});

window.addEventListener('storage', (ev) => {
  if (ev.key !== CLAVE_TEMA) return;
  metaTema.content = ev.newValue === 'light' || ev.newValue === 'dark' ? ev.newValue : 'light dark';
});

/* Aviso discreto cuando no hay conexión */
const avisoRed = $('aviso-red');
function actualizarEstadoRed() {
  if (!avisoRed) return;
  avisoRed.hidden = navigator.onLine !== false;
}
window.addEventListener('online', actualizarEstadoRed);
window.addEventListener('offline', actualizarEstadoRed);
actualizarEstadoRed();

/* Invitación a instalar (Android e iPhone) */
iniciarInstalacion({
  caja: $('barra-instalar'),
  texto: $('instalar-texto'),
  btnInstalar: $('btn-instalar'),
  btnCerrar: $('btn-instalar-cerrar'),
});

/* Registro del Service Worker */
if ('serviceWorker' in navigator && window.isSecureContext) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('./sw.js', { scope: './' }).catch(() => {
      // Si el registro falla en entornos restringidos, la página sigue operativa.
    });
  });
}

if (/^#e[1-4]$/.test(location.hash)) {
  ir(Number(location.hash.slice(2)));
} else {
  ir(1);
}
