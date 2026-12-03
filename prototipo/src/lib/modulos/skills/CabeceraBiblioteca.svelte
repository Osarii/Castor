<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { NOTA_ALMACENAMIENTO_QUIMERA, type ProyectoDestino } from './instalacionModelo';

  type SeccionPanel = 'catalogo' | 'rankings' | 'empresas' | 'instalados' | 'reforzados' | 'github' | 'locales';

  let {
    seccion,
    modoComplementos = false,
    listaProyectos,
    proyectoActivo,
    totalInstalados = 0,
    totalReforzados = 0,
    totalReforzadosActivos = 0,
    alCambiarSeccion,
    alSeleccionarProyecto,
  }: {
    seccion: SeccionPanel;
    modoComplementos?: boolean;
    listaProyectos: ProyectoDestino[];
    proyectoActivo: ProyectoDestino | null;
    totalInstalados?: number;
    totalReforzados?: number;
    totalReforzadosActivos?: number;
    alCambiarSeccion: (nueva: SeccionPanel) => void;
    alSeleccionarProyecto: (id: string) => void;
  } = $props();
</script>

<header class="cabecera">
  <div class="intro">
    <h2>{modoComplementos ? 'Complementos' : 'Skills y plugins'}</h2>
    <p>
      {modoComplementos
        ? 'Consulta los MCPs y plugins instalados en este proyecto o explora complementos disponibles para instalar.'
        : 'Explora el catálogo completo, instala skills, agentes y comandos por proyecto, o revisa MCPs y plugins con aprobación reforzada (apagados por defecto y dentro del aislamiento).'}
    </p>
  </div>
  {#if modoComplementos}
    <nav class="modos" aria-label="Complementos instalables e instalados">
      <button type="button" class="b" aria-pressed={seccion === 'catalogo'} onclick={() => alCambiarSeccion('catalogo')}>
        <Icono nombre="descargar" />
        Disponibles
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'reforzados'} onclick={() => alCambiarSeccion('reforzados')}>
        <Icono nombre="herramienta" />
        Instalados
        {#if totalReforzados > 0}<span class="cuenta mono">{totalReforzados}</span>{/if}
      </button>
    </nav>
  {:else}
  <nav class="modos" aria-label="Origen de exploración">
    <button type="button" class="b" aria-pressed={seccion === 'catalogo'} onclick={() => alCambiarSeccion('catalogo')}>
      <Icono nombre="libro" />
      Catálogo completo
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'rankings'} onclick={() => alCambiarSeccion('rankings')}>
      <Icono nombre="onda" />
      Rankings
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'empresas'} onclick={() => alCambiarSeccion('empresas')}>
      <Icono nombre="maletin" />
      Por empresa
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'locales'} onclick={() => alCambiarSeccion('locales')}>
      <Icono nombre="descargar" />
      Skills locales
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'instalados'} onclick={() => alCambiarSeccion('instalados')}>
      <Icono nombre="descargar" />
      Mis instalados
      {#if totalInstalados > 0}
        <span class="cuenta mono">{totalInstalados}</span>
      {/if}
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'reforzados'} onclick={() => alCambiarSeccion('reforzados')}>
      <Icono nombre="escudo" />
      MCPs y plugins
      {#if totalReforzados > 0}
        <span class="cuenta mono">{totalReforzadosActivos}/{totalReforzados}</span>
      {/if}
    </button>
    <button type="button" class="b" aria-pressed={seccion === 'github'} onclick={() => alCambiarSeccion('github')}>
      <Icono nombre="globo" />
      Explorar GitHub
    </button>
  </nav>
  {/if}
</header>

<div class="barra-proyecto" class:sin-destino={!proyectoActivo} aria-label="Proyecto destino de instalación">
  {#if listaProyectos.length > 0 && proyectoActivo}
    <label class="selector-proyecto">
      <span class="etiqueta-proyecto">
        <Icono nombre="maletin" />
        <span>Proyecto destino</span>
      </span>
      <select value={proyectoActivo.id} onchange={(e) => alSeleccionarProyecto((e.currentTarget as HTMLSelectElement).value)}>
        {#each listaProyectos as p (p.id)}
          <option value={p.id}>{p.nombre}</option>
        {/each}
      </select>
    </label>
    <span class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</span>
  {:else}
    <span class="sin-proyecto">
      <Icono nombre="maletin" />
      <span class="nota">
        Sin proyecto activo: crea o abre un proyecto para instalar elementos. {NOTA_ALMACENAMIENTO_QUIMERA}
      </span>
    </span>
  {/if}
</div>

<style>
  .cabecera {
    display: grid;
    gap: 0.75rem;
    padding-bottom: 0.85rem;
    border-bottom: 1px solid var(--linea);
    min-width: 0;
  }
  .intro { display: grid; gap: 0.3rem; min-width: 0; }
  h2, p { margin: 0; }
  h2 { font-size: 1.1875rem; font-weight: 650; letter-spacing: -0.02em; }
  p { color: var(--txt2); font-size: var(--f-base); line-height: 1.5; max-width: 72ch; }
  .modos {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
    padding: 0.25rem;
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    background: var(--campo);
  }
  .modos .b {
    min-height: var(--h-control);
    padding: 0 0.75rem;
    border-radius: var(--r-sm);
    background: transparent;
    border-color: transparent;
    color: var(--txt2);
    font-size: var(--f-sec);
    font-weight: 550;
  }
  .modos .b:hover:not(:disabled) {
    background: var(--hover);
    color: var(--txt);
  }
  .modos .b[aria-pressed='true'] {
    background: var(--panel);
    color: var(--pri-t);
    border-color: color-mix(in srgb, var(--pri) 45%, var(--linea));
    box-shadow: var(--sombra-tarjeta);
    font-weight: 650;
  }
  .modos .b[aria-pressed='true']:hover:not(:disabled) {
    background: var(--panel);
    border-color: var(--pri);
    color: var(--pri-t);
  }
  .barra-proyecto {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.55rem 1rem;
    padding: 0.65rem 0.9rem;
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    background: var(--panel);
    min-width: 0;
  }
  .barra-proyecto.sin-destino {
    border-color: color-mix(in srgb, var(--atn) 35%, var(--linea));
    background: color-mix(in srgb, var(--atnf) 45%, var(--panel));
  }
  .selector-proyecto {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.45rem 0.6rem;
    font-size: var(--f-sec);
    font-weight: 600;
    color: var(--txt2);
    min-width: 0;
  }
  .etiqueta-proyecto {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    white-space: nowrap;
  }
  .etiqueta-proyecto :global(.ic),
  .sin-proyecto :global(.ic) {
    width: 15px;
    height: 15px;
    color: var(--txt3);
    flex: none;
  }
  .barra-proyecto.sin-destino .sin-proyecto :global(.ic) {
    color: var(--atn);
  }
  .selector-proyecto select {
    height: var(--h-control);
    min-width: 11rem;
    max-width: 100%;
    padding-block: 4px;
    font-weight: 550;
  }
  .sin-proyecto {
    display: flex;
    align-items: start;
    gap: 0.5rem;
    min-width: 0;
  }
  @container biblioteca (max-width: 560px) {
    .barra-proyecto { padding: 0.6rem 0.75rem; }
    .selector-proyecto { width: 100%; }
    .selector-proyecto select { flex: 1 1 10rem; min-width: 0; width: 100%; }
  }
</style>
