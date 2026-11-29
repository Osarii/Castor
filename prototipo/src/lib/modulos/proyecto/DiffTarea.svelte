<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irPestana, nav } = usarNavegacion();

  import { onMount } from 'svelte';
  import { chats, recordarPestana } from '$lib/estado';
  import { leerFase, type ObjetivoPersistente, type DiffArchivoFase } from '$lib/servicios/objetivos';
  import { lineasDiff } from './diffModelo';
  import { claveBorrador } from '$lib/estado/chats.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EntregaPR from './EntregaPR.svelte';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  type Comentario = { id: string; archivo: string; ancla: string; texto: string; resuelto: boolean };
  let diffs = $state<{ corrida: string; archivos: DiffArchivoFase[] }[]>([]);
  let comentarios = $state<Comentario[]>([]);
  let abierto = $state('');
  let texto = $state('');
  let cargando = $state(true);
  let error = $state('');
  let sinEvidencia = $state(false);
  const clave = $derived(`castor:diff-comentarios:${objetivo.id}`);
  const pendientes = $derived(comentarios.filter((c) => !c.resuelto));
  const totalArchivos = $derived(diffs.reduce((n, d) => n + d.archivos.length, 0));

  function guardar() { try { localStorage.setItem(clave, JSON.stringify($state.snapshot(comentarios))); } catch { error = 'No se pudieron guardar los comentarios en este dispositivo.'; } }
  onMount(() => {
    try { comentarios = JSON.parse(localStorage.getItem(clave) ?? '[]'); } catch { comentarios = []; }
    const ids = [...new Set(objetivo.tareas.flatMap((t) => [...(t.historial_misiones ?? []), t.mision].filter((x): x is string => !!x)))];
    // Una corrida en curso aún no tiene evidencia escrita: no es un error del motor.
    const leer = async (id: string) => {
      try { return { corrida: id, archivos: (await leerFase(id, nav.proyecto ?? '')).evidence.file_diffs ?? [] }; }
      catch (e) { if (String(e).includes('os error 2')) { sinEvidencia = true; return { corrida: id, archivos: [] }; } throw e; }
    };
    void Promise.all(ids.map(leer))
      .then((resultado) => { diffs = resultado; })
      .catch((e) => { error = e instanceof Error ? e.message : String(e); })
      .finally(() => { cargando = false; });
  });
  function comentar(archivo: string, ancla: string) {
    if (!texto.trim()) return;
    comentarios = [...comentarios, { id: crypto.randomUUID(), archivo, ancla, texto: texto.trim(), resuelto: false }];
    abierto = ''; texto = ''; guardar();
  }
  function resolver(id: string) { comentarios = comentarios.map((c) => c.id === id ? { ...c, resuelto: !c.resuelto } : c); guardar(); }
  function enviar() {
    if (!nav.proyecto || !pendientes.length) return;
    chats.borradores[claveBorrador(nav.proyecto, nav.tarea)] = `Revisa estos comentarios del diff de «${objetivo.titulo}»:\n\n${pendientes.map((c) => `- ${c.archivo}:${c.ancla}: ${c.texto}`).join('\n')}`;
    irPestana('chat');
    recordarPestana(objetivo.id, 'chat');
  }
</script>

<section class="diff" aria-label="Cambios de la tarea">
  <EntregaPR {objetivo} />
  <header class="cab">
    <div class="tx"><strong>Cambios</strong><span>{totalArchivos ? `${totalArchivos} ${totalArchivos === 1 ? 'archivo' : 'archivos'} · ` : ''}Pulsa + en una línea para comentarla.</span></div>
    <button class="b primario" disabled={!pendientes.length} title={pendientes.length ? 'Abre un borrador en Chat. No se envía ni gasta cuota hasta que pulses Continuar allí.' : 'Primero comenta al menos una línea'} onclick={enviar}>
      Pasar {pendientes.length || ''} {pendientes.length === 1 ? 'comentario' : 'comentarios'} al chat
    </button>
  </header>
  {#if error}
    <div class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudieron leer los cambios</strong><span>El motor no respondió. Revisa que la app de escritorio esté abierta.</span><details><summary>Ver detalle</summary><pre>{error}</pre></details></div></div>
  {/if}
  {#if sinEvidencia && !error}<p class="nota" role="status">Una o más corridas todavía no tienen evidencia disponible.</p>{/if}
  {#if cargando}<div class="esqueleto" role="status" aria-label="Cargando cambios"><i></i><i></i><i></i></div>{/if}
  {#each diffs as corrida (corrida.corrida)}
    {#each corrida.archivos as archivo (`${corrida.corrida}:${archivo.path}`)}
      <article><h3><code title={archivo.path}>{archivo.path}</code><span><b class="mas">+{archivo.added_lines}</b> <b class="menos">−{archivo.removed_lines}</b></span></h3>
        <div class="lineas">{#each lineasDiff(archivo.patch) as linea, indice (`${linea.ancla}:${indice}`)}
          {@const ruta = `${corrida.corrida}:${archivo.path}`}
          {@const claveLinea = `${ruta}:${linea.ancla}`}
          <div class="linea {linea.tipo}"><button class="anotar" aria-label={`Comentar línea ${linea.numero} de ${archivo.path}`} title="Comentar línea" onclick={() => abierto = abierto === claveLinea ? '' : claveLinea}>+</button><span class="numero">{linea.tipo === 'cabecera' ? '' : linea.numero}</span><code>{linea.texto}</code></div>
          {#each comentarios.filter((c) => c.archivo === ruta && c.ancla === linea.ancla) as c (c.id)}<div class="comentario" class:resuelto={c.resuelto}><p>{c.texto}</p><button class="b fantasma" onclick={() => resolver(c.id)}>{c.resuelto ? 'Reabrir' : 'Resolver'}</button></div>{/each}
          {#if abierto === claveLinea}<form class="nuevo" onsubmit={(e) => { e.preventDefault(); comentar(ruta, linea.ancla); }}><label>Comentario en la línea {linea.numero}<textarea bind:value={texto} rows="2" maxlength="2000" required></textarea></label><div class="fila-acc"><button type="button" class="b fantasma" onclick={() => { abierto = ''; texto = ''; }}>Cancelar</button><button type="submit" class="b primario">Guardar</button></div></form>{/if}
        {/each}</div>
        {#if archivo.truncated}<p class="nota">El cambio es más largo de lo que Fiber guarda (32 KiB); se muestra solo el principio.</p>{/if}
      </article>
    {/each}
  {/each}
  {#if !cargando && !error && !totalArchivos}<div class="vacio"><span class="circ"><Icono nombre="check" /></span><strong>Todavía no hay cambios de código</strong><p>Aparecen aquí cuando una fase termina y Fiber guarda su diff.</p></div>{/if}
</section>

<style>
  .nota { margin: 0; padding: 10px 12px; border-radius: 8px; color: var(--texto-2, inherit); background: var(--superficie-2, transparent); font-size: 0.8125rem; }
  .diff{display:grid;gap:12px;max-width:1120px;min-width:0}
  .cab{display:flex;align-items:center;justify-content:space-between;gap:12px}
  .cab .tx{display:grid;gap:1px;min-width:0}.cab .tx span{font-size: var(--f-sec);color:var(--txt3)}
  .diff article{overflow:hidden;border:1px solid var(--linea);border-radius:var(--r-panel);background:var(--panel)}
  .diff h3{display:flex;justify-content:space-between;align-items:center;gap:10px;height:32px;padding:0 10px;margin:0;border-bottom:1px solid var(--linea);font: 500 var(--f-sec) var(--mono)}
  .diff h3 code{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .mas{color:var(--ok);font-weight:600}.menos{color:var(--rojo);font-weight:600}
  .lineas{overflow:auto;background:var(--campo)}
  .linea{display:flex;align-items:stretch;min-width:max-content;font: 0.75rem/1.6 var(--mono);user-select:text}
  .linea.agregada{background:var(--okf)}.linea.quitada{background:var(--rojof)}.linea.cabecera{color:var(--txt3);background:var(--panel)}
  .anotar{width:36px;min-height:36px;flex:none;display:grid;place-items:center;color:var(--pri-t);opacity:0;user-select:none}
  .linea:hover .anotar,.anotar:focus-visible{opacity:1}
  @media(hover:none){.anotar{opacity:1}}
  .numero{width:44px;flex:none;text-align:right;padding-right:10px;color:var(--txt3);user-select:none}
  .linea code{white-space:pre;padding-right:12px}
  .comentario,.nuevo{margin:4px 12px 6px 68px;padding:8px 10px;border:1px solid var(--linea2);border-radius:var(--r-panel);background:var(--panel);font: var(--f-sec)/1.45 var(--sans);user-select:text}
  .comentario{display:flex;align-items:center;gap:8px}.comentario p{flex:1;margin:0}.comentario.resuelto{opacity:.55}.comentario.resuelto p{text-decoration:line-through}
  .nuevo label{display:grid;gap:4px;font-weight:600;color:var(--txt2)}
  .nuevo textarea{width:100%;padding:6px 8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font: inherit;font-weight:400;resize:vertical}
  .nuevo textarea:focus{outline:none;border-color: var(--pri-t);box-shadow:0 0 0 3px var(--prif)}
  .fila-acc{display:flex;justify-content:flex-end;gap:6px;margin-top:6px}
  .nota{margin:0;padding:6px 10px;font-size: var(--f-sec);color:var(--txt3);border-top:1px solid var(--linea)}
  @container ventana (max-width:720px){.cab{flex-wrap:wrap}.anotar{opacity:1}.comentario,.nuevo{margin-left:12px}}
</style>
