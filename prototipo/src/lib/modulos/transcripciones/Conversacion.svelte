<script lang="ts">
  import type { Turno } from '$lib/tipos';

  type Filtro = 'todo' | 'fde' | 'emp';
  let { turnos }: { turnos: Turno[] } = $props();
  let ver = $state<Filtro>('todo');
  const opciones: [Filtro, string][] = [['todo', 'Ambas'], ['fde', 'Consultor'], ['emp', 'Cliente']];
</script>

<div class="tarjeta conversacion">
  <div class="seg" role="group" aria-label="Pistas de la transcripción">
    {#each opciones as [id, texto] (id)}
      <button type="button" class="b fantasma chico" aria-pressed={ver === id} onclick={() => (ver = id)}>{texto}</button>
    {/each}
  </div>
  <div class="chat">
    {#each turnos as t}
      <div class="msj {t.quien}" class:flag={t.choque} class:apagado={ver !== 'todo' && ver !== t.quien}>
        <span class="meta">{t.quien === 'fde' ? 'Consultor' : t.quien === 'emp' ? 'Cliente' : 'Sin pista'} · <span class="mono">{t.t}</span></span>
        {t.texto}
      </div>
    {/each}
  </div>
</div>

<style>
  .conversacion { min-width: 0; padding: 12px; }
  .seg { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 12px; }
  .seg button[aria-pressed='true'] { background: var(--sel); color: var(--pri-t); border-color: currentColor; }
  .chat { display: flex; flex-direction: column; gap: 8px; }
  .msj { max-width: 90%; padding: 8px 12px; border-radius: var(--r-panel); border: 1px solid var(--linea); overflow-wrap: anywhere; }
  .meta { display: block; color: var(--txt2); font-size: var(--f-sec); margin-bottom: 4px; }
  .msj.fde { align-self: flex-end; background: var(--okf); border-bottom-right-radius: 4px; }
  .msj.emp, .msj.sin { align-self: flex-start; background: var(--campo); border-bottom-left-radius: 4px; }
  .msj.flag { border-color: var(--atn); }
  .msj.apagado { background: var(--panel); color: var(--txt2); }

  @container ventana (width > 720px) {
    .msj { max-width: 78%; }
  }
</style>
