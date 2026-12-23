<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { NombreIcono } from '$lib/iconos';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import BarraPestanas from '$lib/ui/BarraPestanas.svelte';
  import { NOTA_ALMACENAMIENTO_QUIMERA, type ProyectoDestino } from './instalacionModelo';

  type SeccionPanel = 'portada' | 'catalogo' | 'rankings' | 'empresas' | 'instalados' | 'reforzados' | 'github' | 'locales';

  let {
    seccion, listaProyectos, proyectoActivo, portada, avisos,
    alCambiarSeccion, alSeleccionarProyecto, children,
  }: {
    seccion: SeccionPanel;
    listaProyectos: ProyectoDestino[];
    proyectoActivo: ProyectoDestino | null;
    portada: Snippet;
    avisos: Snippet;
    alCambiarSeccion: (nueva: SeccionPanel, evento: MouseEvent) => void;
    alSeleccionarProyecto: (id: string) => void;
    children: Snippet;
  } = $props();
  const panel = $props.id();

  const secciones: { id: SeccionPanel; nombre: string; icono: NombreIcono }[] = [
    { id: 'portada', nombre: 'Portada', icono: 'mosaico' },
    { id: 'instalados', nombre: 'Instaladas', icono: 'descargar' },
    { id: 'reforzados', nombre: 'MCPs y plugins', icono: 'escudo' },
    { id: 'locales', nombre: 'Locales', icono: 'panel' },
    { id: 'catalogo', nombre: 'Catálogo', icono: 'libro' },
    { id: 'rankings', nombre: 'Rankings', icono: 'onda' },
    { id: 'empresas', nombre: 'Por empresa', icono: 'maletin' },
    { id: 'github', nombre: 'GitHub', icono: 'globo' },
  ];
</script>

<BarraHerramientas titulo="Skills y plugins">
  {#if proyectoActivo}
    <label>
      <span>Proyecto</span>
      <select class="selector-proyecto" title={NOTA_ALMACENAMIENTO_QUIMERA} value={proyectoActivo.id} onchange={(e) => alSeleccionarProyecto(e.currentTarget.value)}>
        {#each listaProyectos as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
      </select>
    </label>
  {:else}
    <span class="nota-sin-proyecto">Sin proyecto para instalar</span>
  {/if}
</BarraHerramientas>
<div class="pestanas-biblioteca">
  <BarraPestanas etiqueta="Secciones de Skills y plugins" activa={seccion} {panel} seleccionar={(id, e) => alCambiarSeccion(id as SeccionPanel, e)}
    filas={secciones.map(({ id, nombre, icono }) => ({ id, titulo: nombre, icono }))} />
</div>
{#if seccion === 'portada'}
  <div class="biblioteca-contenido portada" id={panel} role="tabpanel" aria-labelledby={`${panel}-portada`}>
    <div class="avisos-envoltura">{@render avisos()}</div>
    {@render portada()}
  </div>
{/if}
<div class="biblioteca-contenido" id={seccion === 'portada' ? undefined : panel} role="tabpanel"
  aria-labelledby={seccion === 'portada' ? undefined : `${panel}-${seccion}`} hidden={seccion === 'portada'}>
  {#if seccion !== 'portada'}<div class="avisos-envoltura">{@render avisos()}</div>{/if}
  {@render children()}
</div>

<style>
  .pestanas-biblioteca { background: var(--hoy-fondo); padding-inline: clamp(8px, 2cqi, 24px); flex: none; }
  .pestanas-biblioteca :global(.pestanas-seccion) { border-bottom-color: color-mix(in srgb, var(--linea) 70%, transparent); gap: 16px; overflow-x: auto; overflow-y: hidden; scrollbar-width: none; }
  .pestanas-biblioteca :global(.pestanas-seccion::-webkit-scrollbar) { display: none; }
  .pestanas-biblioteca :global(.pestana) { font-size: 13px; height: 36px; color: var(--txt2); }
  .pestanas-biblioteca :global(.pestana[aria-selected='true']) { color: var(--hoy-titulo); font-weight: 600; box-shadow: inset 0 -2px var(--hoy-titulo); }
  .pestanas-biblioteca :global(.pestana:focus-visible) { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .biblioteca-contenido { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; overflow: hidden; background: var(--hoy-fondo); container: biblioteca / inline-size; }
  .avisos-envoltura { display: grid; gap: 6px; padding-inline: clamp(20px, 3.6cqi, 48px); flex: none; }
  .avisos-envoltura:empty { display: none; }
  .avisos-envoltura:not(:empty) { padding-top: 12px; }
  label { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 8px; color: var(--txt2); font-size: 13px; }
  .selector-proyecto { max-width: 15rem; min-height: 32px; padding: 4px 10px; border: 0; border-radius: 16px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); }
  .selector-proyecto:hover:not(:disabled) { background: var(--hoy-suave-hover); }
  .selector-proyecto:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .nota-sin-proyecto { font-size: 13px; color: var(--txt2); }
</style>
