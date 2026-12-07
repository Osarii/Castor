<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { fuenteMarcaUnicorn, usarRespaldoFigura } from './figuraAsciiModelo';

  type Escena = { destroy: () => void };
  type Unicorn = {
    addScene: (opciones: { element: HTMLElement; filePath: string; fps: number; dpi: number;
      interactivity: { mouse: { disabled: boolean } } }) => Promise<Escena>;
    destroy: () => void;
  };

  const carpeta = '/vendor/unicornstudio/';
  const idEscena = $props.id();
  const consulta = matchMedia('(prefers-reduced-motion: reduce)');
  let reducidoSistema = $state(consulta.matches);
  let lista = $state(false);
  let fallo = $state(false);
  let arte: HTMLDivElement;
  let datos: HTMLDivElement;

  $effect(() => {
    const cambio = (evento: MediaQueryListEvent) => { reducidoSistema = evento.matches; };
    consulta.addEventListener('change', cambio);
    return () => consulta.removeEventListener('change', cambio);
  });

  function tieneWebGL() {
    try {
      const gl = document.createElement('canvas').getContext('webgl2');
      gl?.getExtension('WEBGL_lose_context')?.loseContext();
      return !!gl;
    } catch { return false; }
  }

  function montarEscena(runtime: Unicorn, nodo: HTMLElement) {
    // Con el JSON en el DOM, v1.4.33 crea el crédito en la microtarea de addScene.
    // Resuelve su imagen antes de asignar src, incluso si WebKit carga imágenes fuera del DOM.
    const imagen = HTMLImageElement.prototype;
    const atributo = Object.getOwnPropertyDescriptor(imagen, 'src');
    const asignar = atributo?.set;
    if (!atributo?.configurable || !asignar) throw new Error();
    Object.defineProperty(imagen, 'src', {
      ...atributo,
      set(this: HTMLImageElement, url: string) { asignar.call(this, fuenteMarcaUnicorn(url)); },
    });
    try {
      return runtime.addScene({ element: nodo, filePath: idEscena, fps: 30, dpi: 1,
        interactivity: { mouse: { disabled: true } } });
    } finally {
      queueMicrotask(() => Object.defineProperty(imagen, 'src', atributo));
    }
  }

  $effect(() => {
    const reducido = reducidoSistema || movimientoReducido();
    if (usarRespaldoFigura({ reducido, webgl: !reducido && !fallo && tieneWebGL(), fallo })) return;

    const nodo = document.createElement('div');
    nodo.className = 'escena-unicorn';
    arte.append(nodo);
    const json = datos;
    const abortar = new AbortController();
    const { signal } = abortar;
    const ventana = window as Window & { UnicornStudio?: Unicorn };
    let script: HTMLScriptElement | undefined;
    let escena: Escena | undefined;
    const perderContexto = () => { fallo = true; lista = false; };
    nodo.addEventListener('webglcontextlost', perderContexto, { capture: true, signal });

    async function iniciar() {
      try {
        const respuesta = await fetch(`${carpeta}escena-local.json`, { signal });
        if (!respuesta.ok) throw new Error();
        const documento = await respuesta.json();
        if (!documento?.options || !Array.isArray(documento.history)) throw new Error();
        if (!ventana.UnicornStudio) {
          await new Promise<void>((resolve, reject) => {
            script = document.createElement('script');
            script.src = `${carpeta}unicornStudio.umd.js`;
            script.addEventListener('load', () => resolve(), { once: true, signal });
            script.addEventListener('error', reject, { once: true, signal });
            signal.addEventListener('abort', reject, { once: true });
            nodo.append(script);
          });
        }
        if (signal.aborted) return;
        // El parámetro filePath también acepta el ID de un nodo con el JSON exportado.
        json.textContent = JSON.stringify(documento);
        const runtime = ventana.UnicornStudio;
        if (!runtime) throw new Error();
        escena = await montarEscena(runtime, nodo);
        if (signal.aborted) escena.destroy();
        else lista = true;
      } catch {
        if (!signal.aborted) { ventana.UnicornStudio?.destroy(); perderContexto(); }
      }
    }

    void iniciar();
    return () => {
      abortar.abort();
      escena?.destroy();
      script?.remove();
      nodo.remove();
      json.textContent = '';
      lista = false;
    };
  });
</script>

<div class="figura" aria-hidden="true" inert>
  {#if !lista}<div class="respaldo"></div>{/if}
  <div class="arte" bind:this={arte}></div>
  <div id={idEscena} bind:this={datos} hidden></div>
</div>

<style>
  .figura { position:relative; width:100%; height:100%; min-height:220px; pointer-events:none; }
  .arte,.respaldo,.arte :global(.escena-unicorn) { position:absolute; inset:0; }
  .respaldo {
    background:radial-gradient(ellipse at 51% 44%, color-mix(in srgb, var(--boton-pri) 36%, transparent), transparent 69%);
  }
  .respaldo::before,.respaldo::after {
    content:''; position:absolute; inset:9% 12%;
    background:radial-gradient(circle, color-mix(in srgb, var(--boton-pri) 58%, white) 0 1px, transparent 1.5px) 0 0 / 6px 6px;
    mask-image:radial-gradient(ellipse at 51% 44%, transparent 16%, #000 30%, transparent 58%);
    transform:rotate(-24deg);
  }
  .respaldo::after { transform:rotate(37deg) scale(.85); opacity:.65; }
</style>
