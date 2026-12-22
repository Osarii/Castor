<script lang="ts">
  import { tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { usarCuaderno } from './cuadernoProyecto.svelte';

  let { proyecto, nuevaTarea }: { proyecto: string; nuevaTarea: (criterio: string) => void } = $props();
  // La Portada se vuelve a montar con cada proyecto.
  // svelte-ignore state_referenced_locally
  const cuaderno = usarCuaderno(proyecto);
  const id = $props.id();
  let nuevo = $state('');

  function agregar(e: SubmitEvent) {
    e.preventDefault();
    cuaderno.agregar(nuevo);
    nuevo = '';
  }
  function ajustarNota(nodo: HTMLTextAreaElement, _nota: string) {
    let vigente = true, ancho = -1;
    function ajustar() {
      if (!vigente) return;
      nodo.style.height = 'auto';
      nodo.style.height = `${nodo.scrollHeight + nodo.offsetHeight - nodo.clientHeight}px`;
    }
    const observador = new ResizeObserver(([entrada]) => {
      if (ancho === entrada.contentRect.width) return;
      ancho = entrada.contentRect.width;
      ajustar();
    });
    observador.observe(nodo);
    ajustar();
    return {
      update() { void tick().then(ajustar); },
      destroy() { vigente = false; observador.disconnect(); },
    };
  }
</script>

<aside class="notas-proyecto" aria-label="Notas y pendientes">
  <h3><label for={`${id}-nota`}>Notas</label></h3>
  <textarea id={`${id}-nota`} value={cuaderno.nota} use:ajustarNota={cuaderno.nota} oninput={e => cuaderno.escribir(e.currentTarget.value)}
    onblur={cuaderno.guardarSiPendiente} placeholder="Acuerdos, accesos, ideas…" title="Se guarda solo en este equipo" rows="3"></textarea>
  <h4>Pendientes {#if cuaderno.pasos.length}<small>{cuaderno.pasos.filter(p => p.hecho).length} de {cuaderno.pasos.length}</small>{/if}</h4>
  {#each cuaderno.pasos as paso (paso.id)}
    <div class="paso" class:hecho={paso.hecho}>
      <label><input type="checkbox" bind:checked={paso.hecho} onchange={cuaderno.guardar} /><span>{paso.texto}</span></label>
      <span class="acciones-paso">
        <button type="button" aria-label={`Crear tarea de ${paso.texto}`} onclick={() => nuevaTarea(paso.texto)}>Crear tarea</button>
        <button type="button" class="quitar" aria-label={`Quitar ${paso.texto}`} onclick={() => cuaderno.quitar(paso.id)}><Icono nombre="cerrar" tamano={14} /></button>
      </span>
    </div>
  {/each}
  <form onsubmit={agregar}><input bind:value={nuevo} aria-label="Nuevo pendiente" placeholder="Añadir pendiente" /></form>
  {#if cuaderno.error}<p role="alert">No se pudieron guardar las notas en este equipo.</p>{/if}
</aside>

<style>
  .notas-proyecto { min-width:0; }
  h3 { margin:0 0 8px; color:var(--hoy-titulo); font-size:23px; font-weight:700; }
  h4 { margin:16px 0 4px; color:var(--txt2); font-family:var(--sans); font-size:14px; font-weight:600; letter-spacing:0; }
  h4 small { margin-inline-start:6px; font-weight:500; font-variant-numeric:tabular-nums; }
  textarea { display:block; box-sizing:border-box; inline-size:100%; min-block-size:88px; max-block-size:17rem; padding:11px 14px; resize:none; border:0; border-radius:12px; background:var(--hoy-fila); color:var(--txt); font:15px/1.5 var(--sans); user-select:text; }
  :is(textarea, form input)::placeholder { color:var(--txt2); opacity:1; }
  .paso { display:flex; align-items:center; gap:8px; min-block-size:34px; }
  .paso label { display:flex; flex:1; align-items:center; gap:10px; min-width:0; font-size:15px; }
  .paso label span { min-width:0; overflow-wrap:anywhere; }
  .paso input { flex:none; inline-size:16px; block-size:16px; margin:0; accent-color:var(--hoy-lleno); }
  .hecho label span { color:var(--txt2); text-decoration:line-through; }
  .acciones-paso { display:flex; flex:none; align-items:center; gap:6px; }
  .acciones-paso button { color:var(--txt2); font-size:14px; font-weight:600; }
  .acciones-paso button:hover { color:var(--hoy-titulo); }
  .quitar { display:grid; place-items:center; inline-size:24px; block-size:24px; }
  form input { inline-size:100%; block-size:36px; padding:0; border:0; background:none; color:var(--txt); font-size:15px; }
  :is(textarea, form input, .acciones-paso button):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; border-radius:6px; }
  textarea:focus-visible { border-radius:12px; outline-offset:-2px; }
  p { margin:8px 0 0; color:var(--hoy-rojo-texto); font-size:14px; }
  @media (hover:hover) and (pointer:fine) {
    .acciones-paso { opacity:0; }
    .paso:is(:hover, :focus-within) .acciones-paso { opacity:1; }
  }
</style>
