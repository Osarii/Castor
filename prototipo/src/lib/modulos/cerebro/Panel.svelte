<script lang="ts">
  import { proyectos, chats, nav } from "$lib/estado";
  import Seccion from "./Seccion.svelte";
  import "./cerebro.css";
  import { repositorioProyecto } from "./modelo";
  let elegido = $state("");
  const id = $derived([elegido, nav.proyecto].find(id => proyectos.lista.some(p => p.id === id)) || proyectos.lista[0]?.id || "");
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(repositorioProyecto(proyecto, chats.contextos[id]?.repo));
</script>
<section class="cerebro-panel" aria-label="Cerebro">
  <header><h2>Cerebro</h2><p>Preguntas, memoria y comprobaciones del trabajo de los agentes.</p></header>
  <label>Proyecto
    <select value={id} disabled={!proyectos.lista.length} onchange={e => elegido = e.currentTarget.value}>
      {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  </label>
  {#if proyecto && repo}<p class="ayuda">{proyecto.nombre} · {repo}</p>{/if}
  <p class="ayuda">Abre solo lo que necesites. Las secciones cerradas no consultan datos; los análisis se ejecutan al pedirlos.</p>
  {#if repo}{#key repo}
    <Seccion titulo="Preguntas pendientes" descripcion="Responde al agente para que pueda continuar." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Preguntas })} />
    <Seccion titulo="Memoria y lecciones" descripcion="Notas compartidas y aprendizajes de los reintentos." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Memoria })} />
    <Seccion titulo="Directorio inteligente" descripcion="Archivos de código y relaciones de importación." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Directorio })} />
    <Seccion titulo="Impacto" descripcion="Revisa quién usa lo que cambió antes de integrarlo." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Impacto })} />
    <Seccion titulo="Secretos y dependencias" descripcion="Analiza los cambios locales y decide si consultar OSV." propiedades={{ repo }} cargar={async () => ({ default: (await import("./vistas")).Seguridad })} />
  {/key}{:else}
    <p class="vacio" role="status">{proyectos.lista.length ? "Selecciona un proyecto con una carpeta local para consultar sus preguntas, memoria y comprobaciones." : "Abre o crea un proyecto con una carpeta local para empezar. Los cupos están disponibles para toda esta PC."}</p>
  {/if}
  <Seccion titulo="Cupos y modelos" descripcion="Reglas de las misiones de todos los proyectos de esta PC." propiedades={{}} cargar={async () => ({ default: (await import("./vistas")).Cupos })} />
</section>
<style>
  .cerebro-panel { display:grid;gap:1rem;min-width:0; }
  header { display:grid;gap:.4rem; }
  h2 { margin:0;font-size:1.1875rem;letter-spacing:-.02em; }
  header p { color:var(--txt2); }
  .vacio { padding:1rem;background:var(--campo);border:1px solid var(--linea);border-radius:var(--r-control); }
</style>
