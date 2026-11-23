<script lang="ts">
  import { proyectos, chats, agregarMensajeChat, cargarTareas, irTarea, tareasUI } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';

  let { abierto, proyectoInicial = '', alCerrar }: { abierto: boolean; proyectoInicial?: string; alCerrar: () => void } = $props();
  let proyectoId = $state('');
  let titulo = $state('');
  let agente = $state<'codex' | 'antigravity'>('codex');
  let criterio = $state('');
  let repo = $state('');
  let base = $state('');
  let archivos = $state('');
  let pruebas = $state('');
  let comando = $state('');
  let error = $state('');
  let ocupado = $state(false);

  $effect(() => {
    if (!abierto) return;
    proyectoId = proyectoInicial || proyectos.lista[0]?.id || '';
  });
  $effect(() => {
    const p = proyectos.lista.find((item) => item.id === proyectoId);
    if (!p) return;
    const contexto = chats.contextos[p.id];
    repo = p.repo || contexto?.repo || '';
    base = p.base_commit || contexto?.base_commit || '';
    archivos = contexto?.archivos_codigo?.join('\n') || '';
    pruebas = contexto?.archivos_pruebas?.join('\n') || '';
    comando = contexto?.test_command || '';
  });

  async function crear(event: SubmitEvent) {
    event.preventDefault();
    const nombre = titulo.trim();
    const proyecto = proyectos.lista.find((p) => p.id === proyectoId);
    const ruta = repo.trim();
    const partida = base.trim();
    const alcance = archivos.split('\n').map((x) => x.trim()).filter(Boolean);
    const aceptacion = pruebas.split('\n').map((x) => x.trim()).filter(Boolean);
    if (!proyecto || !nombre || !ruta || !partida || !alcance.length || !aceptacion.length || !comando.trim()) {
      error = 'Completa el proyecto, nombre, repositorio, base, archivos de código, pruebas y comando de pruebas.';
      return;
    }
    if (aceptacion.some((x) => alcance.includes(x))) { error = 'Los archivos de pruebas no pueden estar en el alcance de escritura.'; return; }
    ocupado = true;
    error = '';
    tareasUI.creando = { proyectoId, titulo: nombre };
    try {
      const objetivo = await servicioObjetivos.crear({
        solicitud_id: crypto.randomUUID(), titulo: nombre,
        politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
        tareas: [{ id: 'principal', criterio: criterio.trim() || nombre, depende_de: [], revision_manual: true, archivos_aceptacion: aceptacion,
          variantes: [{ agente, manifiesto: {
            schema: 'orchestor.mission/v1', name: nombre,
            project: { id: proyecto.trabajo_id ?? proyecto.id, repo: ruta, base_commit: partida, test_command: comando.trim() },
            objective: criterio.trim() || nombre, authorized_files: alcance,
            assignments: [{ agent: agente, write_scope: alcance }],
            budget: { max_provider_invocations: 1, max_repairs: 0 },
          } }],
        }],
      });
      agregarMensajeChat(proyectoId, { rol: 'sistema', texto: `Tarea «${nombre}» creada en pausa. Pulsa «Continuar» en Fases para iniciar el agente y consumir cuota.`, objetivoId: objetivo.id });
      await cargarTareas();
      irTarea(proyectoId, objetivo.id, 'fases');
      titulo = ''; criterio = '';
      alCerrar();
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; tareasUI.creando = null; }
  }
</script>

<svelte:window onkeydown={(e) => { if (abierto && e.key === 'Escape') { e.preventDefault(); alCerrar(); } }} />

{#if abierto}
  <div class="velo"><button class="fondo" aria-label="Cerrar nueva tarea" onclick={alCerrar}></button>
    <div role="dialog" aria-modal="true" aria-labelledby="nueva-tarea-titulo" class="dialogo">
      <header><h2 id="nueva-tarea-titulo">Nueva tarea</h2><button type="button" aria-label="Cerrar" onclick={alCerrar}>×</button></header>
      <p>Crea una tarea en pausa. El agente solo empezará cuando pulses «Continuar» en Fases.</p>
      <form onsubmit={crear}>
        <label>Proyecto<select bind:value={proyectoId} required disabled={ocupado}>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>
        <label>Agente<select bind:value={agente} disabled={ocupado}><option value="codex">Codex</option><option value="antigravity">Antigravity</option></select></label>
        <label>Nombre de la tarea<input name="titulo" bind:value={titulo} maxlength="200" required autocomplete="off" placeholder="Qué debe resolver…" disabled={ocupado} /></label>
        <details><summary>Alcance y pruebas</summary>
          <div class="avanzado">
            <label>Criterio de aceptación<textarea bind:value={criterio} rows="3" placeholder="Resultado verificable…" disabled={ocupado}></textarea></label>
            <label>Ruta del repositorio<input bind:value={repo} autocomplete="off" placeholder="/ruta/al/repositorio" disabled={ocupado} /></label>
            <label>Base Git<input bind:value={base} autocomplete="off" placeholder="Rama o commit base…" disabled={ocupado} /></label>
            <label>Archivos que puede modificar<textarea bind:value={archivos} rows="3" placeholder="Un archivo por línea…" disabled={ocupado}></textarea></label>
            <label>Archivos de prueba<textarea bind:value={pruebas} rows="3" placeholder="Un archivo por línea…" disabled={ocupado}></textarea></label>
            <label>Comando de pruebas<input bind:value={comando} autocomplete="off" placeholder="Comando de pruebas…" disabled={ocupado} /></label>
          </div>
        </details>
        {#if error}<p role="alert" class="error">{error}</p>{/if}
        <footer><button type="button" onclick={alCerrar} disabled={ocupado}>Cancelar</button><button class="primario" type="submit" disabled={ocupado}>{ocupado ? 'Preparando…' : 'Crear tarea en pausa'}</button></footer>
      </form>
    </div>
  </div>
{/if}

<style>
  .velo{position:fixed;inset:0;z-index:60;display:grid;place-items:center;padding:16px;background:rgba(5,8,14,.65);backdrop-filter:var(--blur,blur(12px));-webkit-backdrop-filter:var(--blur,blur(12px))}.fondo{position:absolute;inset:0;width:100%;height:100%;cursor:default}.dialogo{position:relative;width:min(520px,100%);max-height:90vh;overflow:auto;padding:24px;background:var(--panel);border:1px solid var(--linea2);border-radius:16px;box-shadow:0 16px 36px rgba(0,0,0,.35)}header,footer{display:flex;align-items:center;justify-content:space-between;gap:12px}h2{margin:0;font-size:22px;font-weight:700}.dialogo>p{color:var(--txt2);font-size:13px;line-height:1.5}form,.avanzado{display:grid;gap:13px}label{display:grid;gap:5px;font-size:13px;font-weight:600}input,select,textarea{width:100%;padding:10px 12px;background:var(--campo);border:1px solid var(--linea2);border-radius:9px;color:var(--txt);font:inherit}input:focus,select:focus,textarea:focus{border-color:var(--pri);outline:none;box-shadow:0 0 0 3px color-mix(in srgb,var(--pri) 22%,transparent)}details{border-top:1px solid var(--linea);padding-top:12px}summary{cursor:pointer;color:var(--txt2);font-size:13px}.avanzado{padding-top:12px}footer{margin-top:8px}footer button{padding:10px 14px;border-radius:9px;border:1px solid var(--linea2);background:var(--campo);color:var(--txt)}.primario{background:var(--pri)!important;border-color:var(--pri)!important;color:var(--sobre-pri)!important;font-weight:700;box-shadow:0 4px 16px color-mix(in srgb,var(--pri) 30%,transparent)}.error{color:var(--rojo)}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible{outline:2px solid var(--pri);outline-offset:2px}
</style>
