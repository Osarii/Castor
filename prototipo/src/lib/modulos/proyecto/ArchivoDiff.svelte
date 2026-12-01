<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import type { DiffArchivoFase } from '$lib/servicios/objetivos';
  import { TANDA_DIFF, type ComentarioDiff, type LineaDiff } from './diffModelo';
  import type { LectorDiff } from './diffServicio';

  let { archivo, ruta, comentarios, leer, abierto = $bindable(''), texto = $bindable(''), comentar, resolver }: {
    archivo: DiffArchivoFase; ruta: string; comentarios?: Map<string, ComentarioDiff[]>;
    leer: LectorDiff; abierto: string; texto: string;
    comentar: (ancla: string) => void; resolver: (id: string) => void;
  } = $props();
  let expandido = $state(false);
  let limite = $state(TANDA_DIFF);
  let lineas = $state<LineaDiff[]>([]);
  let total = $state(0);
  let cargando = $state(false);
  let error = $state('');
  $effect(() => {
    if (!expandido) { lineas = []; limite = TANDA_DIFF; return; }
    const patch = archivo.patch;
    const hasta = limite;
    let vigente = true;
    cargando = true; error = '';
    void leer(patch, hasta).then((pagina) => {
      if (vigente) { lineas = pagina.lineas; total = pagina.total; }
    }).catch((e) => { if (vigente) error = String(e); })
      .finally(() => { if (vigente) cargando = false; });
    return () => { vigente = false; };
  });
</script>

<article>
  <h3><button class="archivo" aria-expanded={expandido} onclick={() => expandido = !expandido}>
    <span aria-hidden="true">{expandido ? '▾' : '▸'}</span><code title={archivo.path}>{archivo.path}</code>
    <span class="cuenta"><b class="mas">+{archivo.added_lines}</b> <b class="menos">−{archivo.removed_lines}</b></span>
  </button></h3>
  {#if expandido}
    <div class="lineas" transition:suave={{ soloOpacidad:true, lista:lineas.length }} aria-busy={cargando}>
      {#each lineas as linea, indice (`${linea.ancla}:${indice}`)}
        {@const claveLinea = `${ruta}:${linea.ancla}`}
        <div class="linea {linea.tipo}"><button class="anotar" aria-label={`Comentar línea ${linea.numero} de ${archivo.path}`} title="Comentar línea" onclick={() => abierto = abierto === claveLinea ? '' : claveLinea}>+</button><span class="numero">{linea.tipo === 'cabecera' ? '' : linea.numero}</span><code>{linea.texto}</code></div>
        {#each comentarios?.get(linea.ancla) ?? [] as c (c.id)}<div class="comentario" class:resuelto={c.resuelto}><p>{c.texto}</p><button class="b fantasma" onclick={() => resolver(c.id)}>{c.resuelto ? 'Reabrir' : 'Resolver'}</button></div>{/each}
        {#if abierto === claveLinea}<form class="nuevo" onsubmit={(e) => { e.preventDefault(); comentar(linea.ancla); }}><label>Comentario en la línea {linea.numero}<textarea bind:value={texto} rows="2" maxlength="2000" required></textarea></label><div class="fila-acc"><button type="button" class="b fantasma" onclick={() => { abierto = ''; texto = ''; }}>Cancelar</button><button type="submit" class="b primario">Guardar</button></div></form>{/if}
      {/each}
    </div>
    {#if cargando}<p class="nota" role="status">Leyendo líneas…</p>{/if}
    {#if error}<p transition:suave|global class="nota" role="alert">{error}</p>{/if}
    {#if lineas.length < total}<button class="b fantasma mostrar" disabled={cargando} onclick={() => limite += TANDA_DIFF}>Mostrar más ({lineas.length} de {total} líneas)</button>{/if}
    {#if archivo.truncated}<p class="nota">El cambio es más largo de lo que Fiber guarda (32 KiB); se muestra solo el principio.</p>{/if}
  {/if}
</article>

<style>
  article{overflow:hidden;border:1px solid var(--linea);border-radius:var(--r-panel);background:var(--panel);content-visibility:auto;contain-intrinsic-size:auto 38px}
  h3{margin:0;font:500 var(--f-sec) var(--mono)}
  .archivo{display:flex;align-items:center;gap:10px;min-height:36px;padding:0 10px;width:100%;text-align:left;font:inherit;color:var(--txt)}
  .archivo code{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .cuenta{margin-left:auto;flex:none}.mas{color:var(--ok);font-weight:600}.menos{color:var(--rojo);font-weight:600}
  .lineas{overflow:auto;background:var(--campo);border-top:1px solid var(--linea)}
  .linea{display:flex;align-items:stretch;min-width:max-content;font:0.75rem/1.6 var(--mono);user-select:text;content-visibility:auto;contain-intrinsic-size:auto 36px}
  .linea.agregada{background:var(--okf)}.linea.quitada{background:var(--rojof)}.linea.cabecera{color:var(--txt3);background:var(--panel)}
  .anotar{width:36px;min-height:36px;flex:none;display:grid;place-items:center;color:var(--pri-t);opacity:0;user-select:none}
  .linea:hover .anotar,.anotar:focus-visible{opacity:1}
  @media(hover:none){.anotar{opacity:1}}
  .numero{width:44px;flex:none;text-align:right;padding-right:10px;color:var(--txt3);user-select:none}
  .linea code{white-space:pre;padding-right:12px}
  .comentario,.nuevo{margin:4px 12px 6px 68px;padding:8px 10px;border:1px solid var(--linea2);border-radius:var(--r-panel);background:var(--panel);font:var(--f-sec)/1.45 var(--sans);user-select:text}
  .comentario{display:flex;align-items:center;gap:8px}.comentario p{flex:1;margin:0}.comentario.resuelto{opacity:.55}.comentario.resuelto p{text-decoration:line-through}
  .nuevo label{display:grid;gap:4px;font-weight:600;color:var(--txt2)}
  .nuevo textarea{width:100%;padding:6px 8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;font-weight:400;resize:vertical}
  .nuevo textarea:focus{outline:none;border-color:var(--pri-t);box-shadow:0 0 0 3px var(--prif)}
  .fila-acc{display:flex;justify-content:flex-end;gap:6px;margin-top:6px}.mostrar{margin:6px 10px}
  .nota{margin:0;padding:6px 10px;font-size:var(--f-sec);color:var(--txt3);border-top:1px solid var(--linea)}
  @container ventana (max-width:720px){.anotar{opacity:1}.comentario,.nuevo{margin-left:12px}}
</style>
