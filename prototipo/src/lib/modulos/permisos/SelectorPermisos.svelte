<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { CONFIRMACION_COMPLETO, DESCRIPCIONES, LIMITACION_MOTOR, NOMBRES, normalizarModo, type ModoPermisos } from './modelo';
  let { valor, deshabilitado = false, alCambiar }: { valor: ModoPermisos; deshabilitado?: boolean; alCambiar: (modo: ModoPermisos) => void } = $props();
  function elegir(event: Event) {
    const select = event.currentTarget as HTMLSelectElement;
    const modo = normalizarModo(select.value);
    select.value = valor;
    if (modo === 'completo' && !window.confirm(CONFIRMACION_COMPLETO)) return;
    alCambiar(modo);
  }
</script>

<div class="permisos">
  <label>Permisos de la IA
    <select value={valor} onchange={elegir} disabled={deshabilitado}>
      {#each ['medio', 'completo', 'estricto'] as modo}<option value={modo}>{NOMBRES[modo as ModoPermisos]}</option>{/each}
    </select>
  </label>
  <p>{DESCRIPCIONES[valor]}</p>
  <details use:plegable>
    <summary>Ver alcance y límites del motor</summary>
    <p>{LIMITACION_MOTOR}</p>
  </details>
</div>

<style>
  .permisos { display:grid; gap:8px; }
  label { display:grid; gap:6px; font-size:0.8125rem; font-weight:600; }
  select { width:100%; min-height:40px; padding:8px 12px; border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); font:inherit; }
  select:focus-visible, summary:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  summary { cursor:default; padding-block:8px; color:var(--txt); font-size:0.8125rem; }
  p { margin:0; color:var(--txt2); font-size:0.8125rem; line-height:1.5; overflow-wrap:anywhere; }
</style>
