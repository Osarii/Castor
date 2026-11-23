<script lang="ts">
  import { onMount } from 'svelte';
  import { chats, irPestana, recordarPestana, nav } from '$lib/estado';
  import { leerFase, type ObjetivoPersistente, type DiffArchivoFase } from '$lib/servicios/objetivos';
  import { lineasDiff } from './diffModelo';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  type Comentario = { id: string; archivo: string; ancla: string; texto: string; resuelto: boolean };
  let diffs = $state<{ corrida: string; archivos: DiffArchivoFase[] }[]>([]);
  let comentarios = $state<Comentario[]>([]);
  let abierto = $state('');
  let texto = $state('');
  let cargando = $state(true);
  let error = $state('');
  const clave = $derived(`castor:diff-comentarios:${objetivo.id}`);
  const pendientes = $derived(comentarios.filter((c) => !c.resuelto));

  function guardar() { try { localStorage.setItem(clave, JSON.stringify($state.snapshot(comentarios))); } catch { error = 'No se pudieron guardar los comentarios en este dispositivo.'; } }
  onMount(() => {
    try { comentarios = JSON.parse(localStorage.getItem(clave) ?? '[]'); } catch { comentarios = []; }
    const ids = [...new Set(objetivo.tareas.flatMap((t) => [...(t.historial_misiones ?? []), t.mision].filter((x): x is string => !!x)))];
    void Promise.all(ids.map(async (id) => ({ corrida: id, archivos: (await leerFase(id, nav.proyecto ?? '')).evidence.file_diffs ?? [] })))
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
    chats.borradores[nav.proyecto] = `Revisa estos comentarios del diff de «${objetivo.titulo}»:\n\n${pendientes.map((c) => `- ${c.archivo}:${c.ancla}: ${c.texto}`).join('\n')}`;
    irPestana('chat');
    recordarPestana(objetivo.id, 'chat');
  }
</script>

<section class="diff" aria-label="Diff de la tarea">
  <header><div><h2>Diff</h2><p>Revisa los cambios de las corridas de Fiber y comenta en líneas concretas.</p><small>Se abrirá un borrador en Chat; pulsa «Continuar» allí para enviarlo y consumir cuota.</small></div><button class="primario" disabled={!pendientes.length} onclick={enviar}><span>Enviar al agente</span><small>{pendientes.length} comentarios sin resolver</small></button></header>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if cargando}<p role="status">Cargando cambios…</p>{/if}
  {#each diffs as corrida (corrida.corrida)}
    {#each corrida.archivos as archivo (`${corrida.corrida}:${archivo.path}`)}
      <article><h3><code>{archivo.path}</code><span>+{archivo.added_lines} −{archivo.removed_lines}</span></h3>
        <div class="lineas">{#each lineasDiff(archivo.patch) as linea, indice (`${linea.ancla}:${indice}`)}
          {@const ruta = `${corrida.corrida}:${archivo.path}`}
          {@const claveLinea = `${ruta}:${linea.ancla}`}
          <div class="linea {linea.tipo}"><button class="anotar" aria-label={`Comentar línea ${linea.numero} de ${archivo.path}`} title="Comentar línea" onclick={() => abierto = abierto === claveLinea ? '' : claveLinea}>+</button><span class="numero">{linea.tipo === 'cabecera' ? '' : linea.numero}</span><code>{linea.texto}</code></div>
          {#each comentarios.filter((c) => c.archivo === ruta && c.ancla === linea.ancla) as c (c.id)}<div class="comentario" class:resuelto={c.resuelto}><p>{c.texto}</p><button onclick={() => resolver(c.id)}>{c.resuelto ? 'Reabrir' : 'Resolver'}</button></div>{/each}
          {#if abierto === claveLinea}<form class="nuevo" onsubmit={(e) => { e.preventDefault(); comentar(ruta, linea.ancla); }}><label>Comentario en línea {linea.numero}<textarea bind:value={texto} rows="2" maxlength="2000" required></textarea></label><button type="submit">Guardar comentario</button></form>{/if}
        {/each}</div>
        {#if archivo.truncated}<p>Parche truncado por Fiber a 32 KiB.</p>{/if}
      </article>
    {/each}
  {/each}
  {#if !cargando && !diffs.some((d) => d.archivos.length)}<div class="vacio"><h3>Sin cambios de código todavía</h3><p>Las corridas verificadas de Fiber aparecerán aquí cuando registren un diff.</p></div>{/if}
</section>

<style>
  .diff{display:grid;gap:16px;max-width:1120px;min-width:0}.diff>header{display:flex;justify-content:space-between;align-items:start;gap:16px}.diff h2{margin:0;font-size:23px}.diff header p,.vacio p{color:var(--tx-2);font-size:13px}.primario{background:var(--pri);color:var(--sobre-pri);border-radius:9px;padding:10px 13px;font-weight:700;white-space:nowrap}.primario:disabled{opacity:.5}.diff article{overflow:hidden;border:1px solid var(--borde);border-radius:10px;background:var(--superficie)}.diff h3{display:flex;justify-content:space-between;gap:10px;padding:11px 13px;margin:0;border-bottom:1px solid var(--line);font-size:12px;overflow-wrap:anywhere}.diff h3 span{color:var(--ac);white-space:nowrap}.lineas{overflow:auto}.linea{display:flex;align-items:stretch;min-width:max-content;font:12px/1.6 var(--mono)}.linea.agregada{background:color-mix(in srgb,var(--ok) 12%,transparent)}.linea.quitada{background:color-mix(in srgb,#d8705f 13%,transparent)}.linea.cabecera{color:var(--tx-3);background:var(--bloque-2)}.anotar{width:32px;min-height:28px;flex:none;color:var(--acento);opacity:1}.linea:hover .anotar,.anotar:focus-visible{opacity:1}.numero{width:45px;flex:none;text-align:right;padding-right:9px;color:var(--tx-3);user-select:none}.linea code{white-space:pre;padding-right:12px}.comentario,.nuevo{margin:5px 12px 5px 70px;padding:10px;border:1px solid var(--borde);border-radius:8px;background:var(--superficie-secundaria);font-size:13px}.comentario.resuelto{opacity:.55}.comentario p{margin:0 0 5px}.comentario button,.nuevo button{color:var(--ac);font-weight:700}.nuevo label{display:grid;gap:5px}.nuevo textarea{width:100%;padding:7px;border:1px solid var(--line-2);border-radius:6px;background:var(--bloque);color:var(--tx);font:inherit}.vacio{padding:24px;background:var(--superficie);border:1px solid var(--borde);border-radius:10px}.vacio h3{margin:0}button:focus-visible,textarea:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@media(max-width:720px){.diff>header{display:grid}.anotar{opacity:1}}
  .comentario.resuelto p{display:none}.diff header small{display:block;margin-top:7px;color:var(--texto-secundario);font-size:12px;line-height:1.4}.diff header>div{max-width:68ch}.diff header>div p{line-height:1.5}
</style>
