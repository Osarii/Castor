<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { proyectos, tareasUI } from '../../src/lib/estado';
  import { CLAVE_VERSIONES } from '../../src/lib/modulos/notas/modelo';
  import Principal from '../../src/lib/shell/Principal.svelte';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'lista';
  const notas = [
    {
      id: 'senderos', fecha: '2026-12-22T16:30:00.000Z',
      texto: 'Un mapa para volver al sendero\nPrimero, recorré el tramo entre el puente y el mirador. Marcá dónde hay agua y en qué puntos se pierde la señal.\n\nEl sábado salimos a las seis. Si amanece lloviendo, dejamos el mapa impreso en la entrada y hacemos el recorrido corto.',
    },
    {
      id: 'libros', fecha: '2026-12-20T16:30:00.000Z',
      texto: 'Libros para enero\nPreguntale a Ana por el libro que recomendó en la última reunión.\nApartá un rato el domingo para pasar por la biblioteca.',
    },
    {
      id: 'mercado', fecha: '2026-12-18T16:30:00.000Z',
      texto: 'Antes de ir al mercado\nLlevá la bolsa grande y buscá naranjas para el fresco.',
    },
    {
      id: 'casa', fecha: null,
      texto: 'Ideas para el patio\nDejá espacio para el helecho al lado de la puerta.',
    },
  ];

  localStorage.setItem('quimera:notas-rapidas:v2', estado === 'error' ? '{'
    : JSON.stringify(estado === 'vacio' || estado === 'nueva' ? [] : notas));
  localStorage.setItem(CLAVE_VERSIONES, JSON.stringify(estado === 'lista' || estado === 'busqueda'
    ? [{ id: 'revision-sendero', fecha: notas[0].fecha, texto: 'Un mapa para volver al sendero\nRecorré el tramo del puente al mirador.' }] : []));

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.cargado = true;
  tareasUI.cargado = true;
  usarNavegacion().irSeccion('notas');

  function preparar(nodo: HTMLElement) {
    if (!['nueva', 'busqueda'].includes(estado)) return;
    const observador = new MutationObserver(() => {
      if (estado === 'busqueda') {
        const campo = nodo.querySelector<HTMLInputElement>('input[aria-label="Buscar notas"]');
        if (!campo) return;
        campo.value = 'libros';
        campo.dispatchEvent(new Event('input', { bubbles: true }));
      } else {
        const boton = nodo.querySelector<HTMLButtonElement>('button[aria-keyshortcuts="Meta+N"]:enabled');
        if (!boton) return;
        boton.click();
        queueMicrotask(() => {
          const titulo = nodo.querySelector<HTMLTextAreaElement>('textarea[aria-label="Primera línea de la nota"]');
          if (!titulo) return;
          titulo.value = 'Ideas para el próximo paseo\nRevisá si el mirador abre el domingo.';
          titulo.dispatchEvent(new Event('input', { bubbles: true }));
          nodo.querySelector<HTMLTextAreaElement>('textarea[aria-label="Texto de la nota"]')?.blur();
        });
      }
      observador.disconnect();
    });
    observador.observe(nodo, { childList: true, subtree: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:preparar><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
