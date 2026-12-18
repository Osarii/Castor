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

<form class="nueva" onsubmit={crear}>
  <input bind:this={entrada} bind:value={textoNuevo} aria-label="Nueva tarjeta manual" placeholder="Nueva tarjeta…" required />
  <button class="control-vista" type="submit">Añadir</button>
</form>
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
            <strong>{tarjeta.texto}</strong>
            <span class="meta">Manual{tarjeta.columnaAnterior ? ` · Antes: ${tarjeta.columnaAnterior}` : ''}</span>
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

<style>
  .nueva, .acciones { display:flex; gap:6px; }
  .acciones { flex-wrap:wrap; }
  .nueva input { flex:1; width:0; min-width:0; }
  textarea, input { background:var(--bg); color:var(--txt); border:1px solid var(--linea); border-radius:6px; padding:6px; font:inherit; }
  textarea { display:block; box-sizing:border-box; width:100%; resize:vertical; margin:4px 0 6px; }
  ul { list-style:none; padding:0; margin:0; display:grid; gap:8px; }
  li { border:1px solid var(--linea); border-radius:var(--r-tarjeta); background:var(--superficie); overflow-wrap:anywhere; }
  .destino { border-color:var(--acento-texto); }
  summary { cursor:pointer; padding:10px; }
  summary[draggable="true"] { cursor:grab; }
  .meta { display:block; color:var(--txt2); font-size:var(--f-etiqueta); margin-top:4px; }
  .detalle { border-top:1px solid var(--linea); display:grid; gap:10px; padding:10px; }
  h4, p { margin:0; }
  h4 { font-size:inherit; }
  p { white-space:pre-wrap; margin-top:4px; }
  .solo-lectura { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
</style>
