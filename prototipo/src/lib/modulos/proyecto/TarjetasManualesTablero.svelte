<script lang="ts">
  import { tick } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { crearTarjetaManual, moverTarjetaManual, type TarjetaManual } from './tarjetasManualesModelo';

  let { tarjetas, guardar, nuevaTarea }: {
    tarjetas: TarjetaManual[]; guardar: (tarjetas: TarjetaManual[]) => void; nuevaTarea: (texto: string) => void;
  } = $props();
  let textoNuevo = $state('');
  let entrada: HTMLInputElement;
  let arrastrada = $state<string>();
  let destino = $state<string>();
  let anuncio = $state('');

  function crear(e: SubmitEvent) {
    e.preventDefault();
    const texto = textoNuevo.trim();
    if (!texto) return;
    guardar([...tarjetas, crearTarjetaManual(crypto.randomUUID(), texto)]);
    textoNuevo = '';
    anuncio = 'Tarjeta creada.';
  }

  function escribir(e: SubmitEvent, tarjeta: TarjetaManual, campo: 'texto' | 'comentario') {
    e.preventDefault();
    const form = e.currentTarget as HTMLFormElement;
    const texto = String(new FormData(form).get(campo) ?? '').trim();
    if (!texto) return;
    guardar(tarjetas.map(t => t.id !== tarjeta.id ? t : campo === 'texto'
      ? { ...t, texto }
      : { ...t, comentarios: [...t.comentarios, texto] }));
    if (campo === 'comentario') form.reset();
    anuncio = campo === 'texto' ? 'Tarjeta guardada.' : 'Comentario añadido.';
  }

  function mover(id: string, indice: number, foco?: HTMLElement) {
    const ordenadas = moverTarjetaManual(tarjetas, id, indice);
    if (ordenadas === tarjetas) return;
    guardar(ordenadas);
    anuncio = `Tarjeta movida a la posición ${indice + 1} de ${ordenadas.length}.`;
    if (foco) void tick().then(() => {
      const boton = foco as HTMLButtonElement;
      (boton.disabled ? boton.closest('details')?.querySelector('summary') : boton)?.focus();
    });
  }

  function iniciarArrastre(e: DragEvent, id: string) {
    if (!e.dataTransfer) return;
    arrastrada = id;
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', id);
  }
  function recibirArrastre(e: DragEvent, id: string) {
    if (!arrastrada || arrastrada === id) return;
    e.preventDefault();
    destino = id;
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
  }
  function finArrastre() { arrastrada = destino = undefined; }
  function soltar(e: DragEvent, indice: number) {
    if (!arrastrada) return;
    e.preventDefault();
    mover(arrastrada, indice);
    finArrastre();
  }
  function borrar(tarjeta: TarjetaManual) {
    if (!window.confirm(`¿Borrar la tarjeta «${tarjeta.texto}» y sus comentarios?`)) return;
    guardar(tarjetas.filter(t => t.id !== tarjeta.id));
    anuncio = 'Tarjeta borrada.';
    entrada.focus();
  }
</script>

<div class="solo-lectura" role="status">{anuncio}</div>
{#if tarjetas.length}
  <ul aria-label="Tarjetas manuales">
    {#each tarjetas as tarjeta, indice (tarjeta.id)}
      <li class:destino={destino === tarjeta.id}
        ondragover={e => recibirArrastre(e, tarjeta.id)}
        ondragleave={e => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) destino = undefined; }}
        ondrop={e => soltar(e, indice)}>
        <details use:plegable>
          <summary draggable={tarjetas.length > 1} ondragstart={e => iniciarArrastre(e, tarjeta.id)} ondragend={finArrastre}>
            <i aria-hidden="true"></i>
            <span><strong>{tarjeta.texto}</strong>
            <span class="meta">Tarjeta tuya{tarjeta.columnaAnterior ? ` · Antes: ${tarjeta.columnaAnterior}` : ''}</span></span>
          </summary>
          <div class="detalle">
            <form onsubmit={e => escribir(e, tarjeta, 'texto')}>
              <label>Texto de la tarjeta<textarea name="texto" rows="2" value={tarjeta.texto} required></textarea></label>
              <button class="control-vista" type="submit">Guardar texto</button>
            </form>
            <section aria-label="Comentarios">
              <h4>Comentarios</h4>
              {#each tarjeta.comentarios as comentario}
                <p>{comentario}</p>
              {:else}
                <p class="meta">Todavía no hay comentarios.</p>
              {/each}
            </section>
            <form onsubmit={e => escribir(e, tarjeta, 'comentario')}>
              <label>Nuevo comentario<textarea name="comentario" rows="2" required></textarea></label>
              <button class="control-vista" type="submit">Comentar</button>
            </form>
            <div class="acciones">
              <button class="control-vista" onclick={() => nuevaTarea(tarjeta.texto)}>Crear tarea</button>
              <button class="control-vista" disabled={indice === 0} onclick={e => mover(tarjeta.id, indice - 1, e.currentTarget)}>Subir</button>
              <button class="control-vista" disabled={indice === tarjetas.length - 1} onclick={e => mover(tarjeta.id, indice + 1, e.currentTarget)}>Bajar</button>
              <button class="control-vista" onclick={() => borrar(tarjeta)}>Borrar</button>
            </div>
          </div>
        </details>
      </li>
    {/each}
  </ul>
{/if}
<form class="nueva" onsubmit={crear}>
  <input bind:this={entrada} bind:value={textoNuevo} aria-label="Nueva tarjeta manual" placeholder="Añadir tarjeta" required />
  {#if textoNuevo.trim()}<button class="control-vista" type="submit">Añadir</button>{/if}
</form>

<style>
  .nueva, .acciones { display:flex; gap:6px; }
  .acciones { flex-wrap:wrap; }
  .nueva input { flex:1; inline-size:0; min-inline-size:0; block-size:36px; padding:0; border:0; background:none; color:var(--txt); font-size:15px; }
  :is(input, textarea)::placeholder { color:var(--txt2); opacity:1; }
  .nueva input:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; border-radius:6px; }
  textarea { display:block; box-sizing:border-box; inline-size:100%; margin:4px 0 8px; padding:9px 12px; resize:vertical; border:0; border-radius:12px; background:var(--hoy-fila); color:var(--txt); font:15px/1.45 var(--sans); }
  textarea:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  ul { display:grid; margin:0; padding:0; list-style:none; }
  li { overflow-wrap:anywhere; }
  .destino summary { background:var(--hoy-suave); }
  summary { display:grid; grid-template-columns:13px minmax(0, 1fr); gap:12px; margin-inline:-10px; padding:10px; border-radius:12px; list-style:none; cursor:default; }
  summary::-webkit-details-marker { display:none; }
  summary:hover, details[open] > summary { background:var(--hoy-fila); }
  summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  summary[draggable='true'] { cursor:grab; }
  i { inline-size:11px; block-size:11px; margin-top:5px; border-radius:2.5px; background:var(--figura-pendiente); transform:rotate(45deg); }
  strong { display:block; font-size:15px; font-weight:600; line-height:1.35; }
  .meta { display:block; margin-top:2px; color:var(--txt2); font-size:14px; }
  .detalle { display:grid; gap:12px; padding:8px 0 14px 15px; font-size:14px; }
  h4, p { margin:0; }
  h4 { color:var(--hoy-titulo); font:600 14px var(--sans); letter-spacing:0; }
  p { margin-top:4px; white-space:pre-wrap; }
  .solo-lectura { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); }
</style>
