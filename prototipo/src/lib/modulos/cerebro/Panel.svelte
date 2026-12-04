<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { proyectos, chats, nav } from '$lib/estado';
  import PaginaPanel from '$lib/ui/PaginaPanel.svelte';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import SeccionPanel from '$lib/ui/SeccionPanel.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Seccion from './Seccion.svelte';
  import './cerebro.css';
  import { repositorioProyecto } from './modelo';

  let elegido = $state('');
  const id = $derived([elegido, nav.proyecto].find(id => proyectos.lista.some(p => p.id === id)) || proyectos.lista[0]?.id || '');
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(repositorioProyecto(proyecto, chats.contextos[id]?.repo));
</script>

<div class="cerebro-panel">
  <PaginaPanel titulo="Cerebro" icono="nodo" detalle="Preguntas, memoria y comprobaciones del trabajo de los agentes.">
    {#snippet barra()}
      <BarraAcciones etiqueta="Proyecto consultado">
        <label class="selector">Proyecto
          <select value={id} disabled={!proyectos.lista.length} onchange={e => elegido = e.currentTarget.value}>
            {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
            {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
          </select>
        </label>
        {#if proyecto && repo}
          <details use:plegable class="carpeta"><summary>Carpeta del proyecto</summary><p><code>{repo}</code></p></details>
        {/if}
      </BarraAcciones>
    {/snippet}
    {#if repo}
      {#key repo}
        <SeccionPanel titulo="Atención del proyecto">
          <div class="secciones">
            <Seccion titulo="Preguntas pendientes" descripcion="Responde al agente para que pueda continuar." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Preguntas })} />
          </div>
        </SeccionPanel>
        <SeccionPanel titulo="Contexto y memoria">
          <div class="secciones">
            <Seccion titulo="Memoria y lecciones" descripcion="Notas compartidas y aprendizajes de los reintentos." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Memoria })} />
            <Seccion titulo="Directorio inteligente" descripcion="Archivos de código y relaciones de importación." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Directorio })} />
          </div>
        </SeccionPanel>
        <SeccionPanel titulo="Comprobaciones">
          <div class="secciones">
            <Seccion titulo="Impacto" descripcion="Revisa quién usa lo que cambió antes de integrarlo." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Impacto })} />
            <Seccion titulo="Secretos y dependencias" descripcion="Analiza los cambios locales y decide si consultar OSV." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Seguridad })} />
          </div>
        </SeccionPanel>
      {/key}
    {:else if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje} />
    {:else if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
    {:else}
      <EstadoVacio titulo="Hace falta una carpeta local" icono="maletin"
        detalle={proyectos.lista.length ? 'Selecciona un proyecto con una carpeta local para consultar sus preguntas, memoria y comprobaciones.' : 'Abre o crea un proyecto con una carpeta local para empezar. Los cupos están disponibles para toda esta PC.'} />
    {/if}
    <SeccionPanel titulo="Este equipo">
      <div class="secciones">
        <Seccion titulo="Cupos y modelos" descripcion="Reglas de las misiones de todos los proyectos de esta PC." propiedades={{}} cargar={async () => ({ default: (await import("./vistas")).Cupos })} />
      </div>
    </SeccionPanel>
    <details use:plegable class="ayuda"><summary>Cuándo se consultan los datos</summary><p>Abre solo lo que necesites. Las secciones cerradas no consultan datos; los análisis se ejecutan al pedirlos.</p></details>
  </PaginaPanel>
</div>

<style>
  .cerebro-panel { height: 100%; min-width: 0; }
  .selector { flex: 1 1 14rem; max-width: 28rem; }
  .carpeta { min-width: 0; font-size: var(--f-sec); color: var(--txt2); }
  .secciones { border-block: 1px solid var(--linea); }
</style>
