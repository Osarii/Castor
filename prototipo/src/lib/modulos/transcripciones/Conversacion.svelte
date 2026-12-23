<script lang="ts">
  import type { Turno } from '$lib/tipos';

  type Filtro = 'todo' | 'fde' | 'emp';
  let { turnos }: { turnos: Turno[] } = $props();
  let ver = $state<Filtro>('todo');
  const opciones: [Filtro, string][] = [['todo', 'Ambas'], ['fde', 'Consultor'], ['emp', 'Cliente']];
</script>

<div class="conversacion">
  <div class="seg" role="group" aria-label="Pistas de la transcripción">
    {#each opciones as [id, texto] (id)}
      <button type="button" aria-pressed={ver === id} onclick={() => (ver = id)}>{texto}</button>
    {/each}
  </div>
  <ol class="chat">
    {#each turnos as t}
      <li class="msj {t.quien}" class:flag={t.choque} class:apagado={ver !== 'todo' && ver !== t.quien}>
        <p class="meta">
          <strong>{t.quien === 'fde' ? 'Consultor' : t.quien === 'emp' ? 'Cliente' : 'Sin pista'}</strong>
          <span>·</span>
          <time class="hora">{t.t}</time>
          {#if t.choque}<span class="aviso-choque">· Posible contradicción</span>{/if}
        </p>
        <p class="texto">{t.texto}</p>
      </li>
    {/each}
  </ol>
</div>

<style>
  .conversacion { min-width: 0; display: grid; gap: 18px; }
  .seg { display: flex; flex-wrap: wrap; gap: 6px; }
  .seg button {
    min-height: 34px;
    padding: 6px 14px;
    border: 0;
    border-radius: 17px;
    background: transparent;
    color: var(--txt2);
    font: 500 14px var(--sans);
  }
  .seg button:hover { background: var(--hoy-fila); color: var(--txt); }
  .seg button[aria-pressed='true'] { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .seg button:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .chat { display: grid; gap: 16px; margin: 0; padding: 0; list-style: none; }
  .msj {
    display: grid;
    gap: 4px;
    max-width: 66ch;
    padding: 4px 0 4px 16px;
    border-inline-start: 2px solid transparent;
    overflow-wrap: anywhere;
  }
  .msj.fde { border-inline-start-color: var(--hoy-suave-hover); }
  .msj.emp { border-inline-start-color: var(--figura-pendiente); }
  .msj.flag { border-inline-start-color: var(--hoy-rojo-texto); }
  .msj.apagado { opacity: 0.42; }
  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px;
    margin: 0;
    color: var(--txt2);
    font-size: 13px;
  }
  .meta strong { color: var(--txt); font-weight: 600; }
  .hora { font-family: var(--mono); font-size: 13px; font-variant-numeric: tabular-nums; }
  .aviso-choque { color: var(--hoy-rojo-texto); font-weight: 600; }
  .texto { margin: 0; color: var(--txt); font-size: 16px; line-height: 1.55; }
</style>
