<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { modalNativo } from '$lib/ui/transicion';
  import { navegarRecorrido, rutaNavegable, textoPaso, type PasoRecorrido } from './recorridoModelo';
  import { leerCaptura } from './servicio';

  let { id, pasos, ocupado, aviso, abrirWeb, abrirPaso, abrirSistema, cerrar }: {
    id: string; pasos: PasoRecorrido[]; ocupado: boolean; aviso: string;
    abrirWeb?: () => void; abrirPaso?: (paso: number) => void; abrirSistema?: (paso?: number) => void;
    cerrar: () => void;
  } = $props();
  const titulo = $props.id();
  let indice = $state(0);
  let captura = $state('');
  let error = $state('');
  const navegacion = $derived(navegarRecorrido(indice, pasos.length));
  const paso = $derived(pasos[navegacion.actual]);

  $effect(() => {
    const actual = navegacion.actual;
    captura = error = '';
    if (!paso?.captura) return;
    let vigente = true;
    void leerCaptura(id, actual).then(
      imagen => { if (vigente) captura = imagen; },
      fallo => { if (vigente) error = String(fallo); },
    );
    return () => { vigente = false; };
  });

  function mover(delta: number) { indice = navegarRecorrido(indice, pasos.length, delta).actual; }

  function teclado(evento: KeyboardEvent) {
    if (evento.altKey || evento.ctrlKey || evento.metaKey || evento.shiftKey) return;
    if (evento.key === 'ArrowLeft' || evento.key === 'ArrowRight') {
      evento.preventDefault();
      mover(evento.key === 'ArrowLeft' ? -1 : 1);
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<dialog class="vista-escritorio visor" aria-labelledby={titulo} use:modalNativo
  oncancel={evento => { evento.preventDefault(); cerrar(); }}>
  <header class="barra-vista-app">
    <h2 class="titulo-vista-app" id={titulo}>Recorrido del proyecto</h2>
    <span class="relleno-vista"></span>
    {#if abrirWeb}<button class="control-vista primaria-vista" use:relleno disabled={ocupado} onclick={abrirWeb}>{ocupado ? 'Abriendo en Diseño…' : 'Abrir la web'}</button>{/if}
    {#if abrirSistema}<button class="control-vista" disabled={ocupado} onclick={() => abrirSistema?.(navegacion.actual)}>Abrir en el navegador del sistema</button>{/if}
    <button class="control-vista icono-vista" aria-label="Cerrar recorrido" onclick={cerrar}><Icono nombre="cerrar" /></button>
  </header>
  {#if paso}
    <div class="detalle">
      <div class="evidencia">
        {#if captura}<img src={captura} alt={`Captura de ${paso.titulo}`} />
        {:else if error}<p role="alert">{error}</p>
        {:else if paso.captura}<p role="status">Cargando captura…</p>
        {:else if paso.respuesta !== null}<pre>{paso.respuesta}</pre>
        {:else}<p>{paso.estado === 'no_ejecutado' ? 'Paso sin ejecutar.' : 'Sin captura disponible.'}</p>{/if}
      </div>
      <aside aria-live="polite">
        <h3>{paso.titulo}</h3>
        <p>{paso.explicacion}</p>
        <code>{paso.ruta}</code>
        <p class="estado">{textoPaso(paso.estado)}</p>
        {#if paso.error}<p><strong>Por qué:</strong> {paso.error}</p>{/if}
        {#if abrirPaso && rutaNavegable(paso.ruta)}
          <button class="control-vista paso-navegador" disabled={ocupado} onclick={() => abrirPaso?.(navegacion.actual)}>
            Abrir este paso en el navegador
          </button>
        {/if}
      </aside>
    </div>
  {:else}
    <p class="sin-pasos">El plan y el repositorio no aportaron endpoints GET ni comandos de lectura compatibles con el entorno aislado.</p>
  {/if}
  {#if aviso}<p class="aviso" role="status">{aviso}</p>{/if}
  <footer>
    <button class="control-vista" disabled={!navegacion.anterior} onclick={() => mover(-1)}>Anterior</button>
    <span aria-live="polite">{navegacion.indicador}</span>
    <button class="control-vista" disabled={!navegacion.siguiente} onclick={() => mover(1)}>Siguiente</button>
  </footer>
</dialog>

<style>
  .visor { padding:0; width:min(1120px, calc(100vw - 32px)); max-width:none; max-height:calc(100vh - 32px); color:var(--txt); background:var(--panel); border:1px solid var(--linea); border-radius:10px; }
  .visor::backdrop { background:var(--velo, var(--panel)); opacity:.6; }
  .detalle { display:grid; grid-template-columns:minmax(0, 1fr) minmax(210px, 25%); min-height:240px; max-height:calc(100vh - 150px); }
  .evidencia { display:grid; place-items:center; min-width:0; overflow:auto; padding:12px; }
  img { display:block; max-width:100%; max-height:calc(100vh - 180px); object-fit:contain; }
  aside { border-inline-start:1px solid var(--linea); overflow:auto; padding:16px; font-size:13px; overflow-wrap:anywhere; user-select:text; }
  h3 { font-size:15px; margin:0; }
  pre { place-self:start stretch; min-width:0; white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; }
  .estado { font-weight:650; }
  .paso-navegador { margin-top:10px; }
  .sin-pasos { padding:16px; }
  .aviso { margin:0; border-top:1px solid var(--linea); padding:8px 12px; font-size:13px; overflow-wrap:anywhere; user-select:text; }
  footer { display:flex; align-items:center; justify-content:space-between; padding:8px 12px; border-top:1px solid var(--linea); font-size:13px; font-variant-numeric:tabular-nums; }
  @media (max-width:620px) {
    .detalle { grid-template-columns:minmax(0,1fr); overflow:auto; }
    .evidencia { overflow:visible; }
    aside { border-inline-start:0; border-top:1px solid var(--linea); overflow:visible; }
  }
</style>
