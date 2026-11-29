<script lang="ts">
  import type { Turno } from '$lib/tipos';

  type Filtro = 'todo' | 'fde' | 'emp';
  let { turnos }: { turnos: Turno[] } = $props();
  let ver = $state<Filtro>('todo');
  const opciones: [Filtro, string][] = [['todo', 'Ambas'], ['fde', 'FDE'], ['emp', 'Empresario']];
</script>

<div class="blq">
  <div class="seg" role="group" aria-label="Pistas">
    {#each opciones as [id, texto] (id)}
      <button aria-pressed={ver === id} onclick={() => (ver = id)}>{texto}</button>
    {/each}
  </div>
  <div class="chat">
    {#each turnos as t (t.t)}
      <div class="msj {t.quien}" class:flag={t.choque} class:apagado={ver !== 'todo' && ver !== t.quien}>
        <span class="mono">{t.quien === 'fde' ? 'FDE' : t.quien === 'emp' ? 'EMPRESARIO' : 'SIN PISTA'} · {t.t}</span>{t.texto}
      </div>
    {/each}
  </div>
</div>

<style>
  .seg { display: inline-flex; gap: 2px; padding: 3px; border-radius: 12px; background: var(--panel); margin-bottom: 14px; }
  .seg button { padding: 5px 12px; border-radius: 9px; color: var(--txt2); font-size: 0.78125rem; transition: background-color 0.2s; }
  .seg button[aria-pressed='true'] { background: var(--panel); color: var(--txt); box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15); }
  .chat { display: flex; flex-direction: column; gap: 10px; }
  .msj { max-width: 72%; padding: 10px 14px; border-radius: 16px; transition: opacity var(--t-medio); }
  .msj .mono { display: block; color: var(--txt3); margin-bottom: 3px; }
  .msj.fde { align-self: flex-end; background: color-mix(in srgb, var(--ok) 16%, transparent); border-bottom-right-radius: 5px; }
  .msj.emp { align-self: flex-start; background: var(--panel); border-bottom-left-radius: 5px; }
  .msj.sin { align-self: flex-start; background: var(--panel); border-bottom-left-radius: 5px; }
  .msj.flag { box-shadow: 0 0 0 1.5px var(--atn); }
  .msj.apagado { opacity: 0.2; }
</style>
