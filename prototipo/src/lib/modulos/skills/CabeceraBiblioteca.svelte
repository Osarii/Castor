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
      Proyecto
      <select class="control-vista" title={NOTA_ALMACENAMIENTO_QUIMERA} value={proyectoActivo.id} onchange={(e) => alSeleccionarProyecto(e.currentTarget.value)}>
        {#each listaProyectos as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
      </select>
    </label>
  {:else}
    <span class="nota">Sin proyecto para instalar</span>
  {/if}
</BarraHerramientas>
<BarraPestanas etiqueta="Secciones de Skills y plugins" activa={seccion} {panel} seleccionar={(id, e) => alCambiarSeccion(id as SeccionPanel, e)}
  filas={secciones.map(({ id, nombre, icono }) => ({ id, titulo: nombre, icono }))} />
{#if seccion === 'portada'}<div class="inspector-escritorio biblioteca-contenido portada" id={panel} role="tabpanel" aria-labelledby={`${panel}-portada`}>{@render avisos()}{@render portada()}</div>{/if}
  <div class="inspector-escritorio biblioteca-contenido" id={seccion === 'portada' ? undefined : panel} role="tabpanel"
    aria-labelledby={seccion === 'portada' ? undefined : `${panel}-${seccion}`} hidden={seccion === 'portada'}>
    {#if seccion !== 'portada'}{@render avisos()}{/if}
    {@render children()}
  </div>

<style>
  .biblioteca-contenido { flex:1; container:biblioteca / inline-size; }
  .portada { padding:0; }
  label { display:flex; flex-wrap:wrap; align-items:center; gap:6px; color:var(--txt2); font-size:var(--f-sec); }
  select { max-width:14rem; background:var(--campo); color:var(--txt); }
</style>
