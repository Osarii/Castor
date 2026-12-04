<script lang="ts">
  import { tick } from 'svelte';
  import { proyectos, chats, nav } from '$lib/estado';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { plegable } from '$lib/ui/transicion';
  import './cerebro.css';
  import { repositorioProyecto } from './modelo';

  const base = $props.id();
  const secciones = [
    { id: 'Cupos', icono: 'ajustes', titulo: 'Cupos y modelos', descripcion: 'Reglas de las misiones de todos los proyectos de esta PC.' },
    { id: 'Directorio', icono: 'codigo', titulo: 'Directorio inteligente', descripcion: 'Archivos de código y relaciones de importación.' },
    { id: 'Gasto', icono: 'onda', titulo: 'Presupuesto estimado', descripcion: '' },
    { id: 'Impacto', icono: 'nodo', titulo: 'Impacto', descripcion: 'Revisa quién usa lo que cambió antes de integrarlo.' },
    { id: 'Memoria', icono: 'libro', titulo: 'Memoria y lecciones', descripcion: 'Notas compartidas y aprendizajes de los reintentos.' },
    { id: 'Preguntas', icono: 'chat', titulo: 'Preguntas pendientes', descripcion: 'Responde al agente para que pueda continuar.' },
    { id: 'Seguridad', icono: 'escudo', titulo: 'Secretos y dependencias', descripcion: 'Analiza los cambios locales y decide si consultar OSV.' },
    { id: 'Veredicto', icono: 'check', titulo: 'Revisión antes de integrar', descripcion: '' },
  ] as const satisfies readonly { id: string; icono: NombreIcono; titulo: string; descripcion: string }[];
  type Seccion = typeof secciones[number];
  let activa = $state.raw<Seccion>();
  let contenido: HTMLDivElement;
  let enfocada = $state(0);
  let navegacion: HTMLElement;
  let ancho = $state(0);
  const horizontal = $derived(ancho <= 520);
  let elegido = $state('');
  const id = $derived([elegido, nav.proyecto].find(id => proyectos.lista.some(p => p.id === id)) || proyectos.lista[0]?.id || '');
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(repositorioProyecto(proyecto, chats.contextos[id]?.repo));
  const ajustesEquipo = $derived(activa?.id === 'Cupos' || activa?.id === 'Gasto');
  const vistaProyecto = $derived(activa && activa.id !== 'Cupos' && activa.id !== 'Gasto' && activa.id !== 'Veredicto' ? activa.id : null);

  function abrir(seccion: Seccion) {
    activa = seccion;
    contenido.scrollTop = 0;
  }

  async function recorrer(e: KeyboardEvent) {
    const anterior = horizontal ? 'ArrowLeft' : 'ArrowUp';
    const siguiente = horizontal ? 'ArrowRight' : 'ArrowDown';
    if (e.key === 'Home') enfocada = 0;
    else if (e.key === 'End') enfocada = secciones.length - 1;
    else if (e.key === anterior) enfocada = (enfocada + secciones.length - 1) % secciones.length;
    else if (e.key === siguiente) enfocada = (enfocada + 1) % secciones.length;
    else return;
    e.preventDefault();
    await tick();
    navegacion.querySelectorAll('button')[enfocada]?.focus();
  }
</script>

<section class="cerebro-panel vista-escritorio" aria-label="Cerebro" bind:clientWidth={ancho}>
  <header class="barra-vista-app">
    <Icono nombre="nodo" /><h2 class="titulo-vista-app">Cerebro</h2>
    <span class="relleno-vista"></span>
    <label class="selector"><span>Proyecto</span>
      <select class="control-vista" aria-label="Proyecto" value={id} disabled={!proyectos.lista.length} onchange={e => elegido = e.currentTarget.value}>
        {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
        {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
      </select>
    </label>
    <details class="popover-vista" use:plegable={{ popover:true }}>
      <summary class="control-vista icono-vista" aria-label="Carpeta del proyecto y ayuda" title="Carpeta del proyecto y ayuda"><Icono nombre="alerta" /></summary>
      <div class="contenido-popover-vista">
        {#if repo}<p><code>{repo}</code></p>{/if}
        <p>Preguntas, memoria y comprobaciones del trabajo de los agentes.</p>
        <p>Cuándo se consultan los datos. Las secciones se cargan al abrirlas y los análisis se ejecutan al pedirlos.</p>
      </div>
    </details>
  </header>
  <div class="cuerpo-cerebro">
    <div class="navegacion desplazable-vista" bind:this={navegacion} role="tablist" aria-label="Secciones de Cerebro" aria-orientation={horizontal ? 'horizontal' : 'vertical'}>
      {#each secciones as seccion, i (seccion.id)}
        <button type="button" id={`${base}-${seccion.id}`} class="fila-vista" role="tab" aria-selected={activa === seccion}
          aria-controls={`${base}-contenido`} tabindex={enfocada === i ? 0 : -1} onfocus={() => enfocada = i}
          onkeydown={recorrer} onclick={() => abrir(seccion)}><Icono nombre={seccion.icono} />{seccion.id}</button>
      {/each}
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (el panel activo es navegable según el patrón de pestañas) -->
    <div class="contenido desplazable-vista" bind:this={contenido} id={`${base}-contenido`} role={activa ? 'tabpanel' : undefined}
      aria-labelledby={activa ? `${base}-${activa.id}` : undefined} tabindex={activa ? 0 : undefined}>
      {#if activa}
        <header class="descripcion">
          <h3>{activa.titulo}</h3>
          {#if activa.descripcion}<p>{activa.descripcion}</p>{/if}
        </header>
        {#if ajustesEquipo}
          {#await import('./Cupos.svelte')}
            <EstadoVacio tipo="cargando" titulo="Cargando reglas…" />
          {:then modulo}
            <modulo.default vista={activa.id === 'Gasto' ? 'gasto' : 'cupos'} />
          {:catch}
            <EstadoVacio tipo="error" titulo="No se pudo abrir esta sección." detalle="Cambia de sección y vuelve para reintentar." />
          {/await}
        {:else if repo}
          {#if vistaProyecto}
            {#key `${repo}:${vistaProyecto}`}
              {#await import('./vistas')}
                <EstadoVacio tipo="cargando" titulo="Cargando sección…" />
              {:then modulo}
                {@const Vista = modulo[vistaProyecto]}
                <Vista {repo} />
              {:catch}
                <EstadoVacio tipo="error" titulo="No se pudo abrir esta sección." detalle="Cambia de sección y vuelve para reintentar." />
              {/await}
            {/key}
          {:else}
            {#key id}
              {#await import('./SeleccionVeredicto.svelte')}
                <EstadoVacio tipo="cargando" titulo="Cargando fases…" />
              {:then modulo}
                <modulo.default proyectoId={id} />
              {:catch}
                <EstadoVacio tipo="error" titulo="No se pudo abrir esta sección." detalle="Cambia de sección y vuelve para reintentar." />
              {/await}
            {/key}
          {/if}
        {:else if proyectos.error}
          <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje} />
        {:else if !proyectos.cargado && !proyectos.lista.length}
          <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
        {:else}
          <EstadoVacio titulo="Hace falta una carpeta local" icono="maletin"
            detalle={proyectos.lista.length ? 'Selecciona un proyecto con una carpeta local para consultar sus preguntas, memoria y comprobaciones.' : 'Abre o crea un proyecto con una carpeta local para empezar. Los cupos están disponibles para toda esta PC.'} />
        {/if}
      {:else}
        <EstadoVacio icono="nodo" titulo="Selecciona una sección" />
      {/if}
    </div>
  </div>
</section>

<style>
  .cerebro-panel { height:100%; display:flex; flex-direction:column; container:cerebro / inline-size; }
  .selector { display:flex; flex:none; align-items:center; width:min(56%, 24rem); gap:6px; }
  .selector select { flex:1; width:0; }
  .cuerpo-cerebro { display:grid; grid-template-columns:minmax(8rem, 19%) minmax(0, 1fr); flex:1; min-height:0; }
  .cerebro-panel .navegacion { display:flex; flex-direction:column; align-items:stretch; gap:2px; padding:6px; padding-block-end:calc(6px + var(--reserva-launchpad, 0px)); border-right:1px solid var(--borde-vista); background:var(--lateral-vista); }
  .navegacion button { display:flex; align-items:center; flex:none; gap:8px; min-height:36px; padding:0 8px; border-radius:var(--r-sm); color:var(--txt2); white-space:nowrap; }
  .contenido { padding-inline:12px; }
  .contenido:focus-visible { outline-offset:-2px; }
  .descripcion { padding-block:9px; margin-bottom:8px; border-bottom:1px solid var(--borde-vista); }
  .descripcion p { color:var(--txt2); font-size:var(--f-sec); }
  @container cerebro (max-width:520px) {
    .cuerpo-cerebro { grid-template-columns:minmax(0,1fr); grid-template-rows:auto minmax(0,1fr); }
    .cerebro-panel .navegacion { flex-direction:row; padding:4px 6px; overflow-x:auto; border-right:0; border-bottom:1px solid var(--borde-vista); scrollbar-width:thin; }
    .selector > span { display:none; }
  }
  @media (any-pointer:coarse) { .navegacion button { min-height:44px; } }
</style>
