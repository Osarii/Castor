<script lang="ts">
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import { resumirAlcance } from '$lib/modulos/persistente/alcance';
  import { AGENTES, NOMBRE_AGENTE, type Agente } from '$lib/util/rolesAgentes';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import type { CuentaCuota } from '$lib/modulos/cuotas/modelo';
  import { cambiarAgente } from './modelo';
  let { texto = $bindable(''), deshabilitado = false, cuentas }: { texto?: string; deshabilitado?: boolean; cuentas: CuentaCuota[] } = $props();
  let error = $state('');
  let avanzado = $state(false);
  const plan = $derived.by(() => {
    try { const p = JSON.parse(texto); return p?.politica && Array.isArray(p.tareas) ? p as NuevoObjetivoInput : null; }
    catch { return null; }
  });
  function editar(cambio: (p: NuevoObjetivoInput) => NuevoObjetivoInput | void) {
    try {
      const p = JSON.parse(texto) as NuevoObjetivoInput;
      texto = JSON.stringify(cambio(p) || p, null, 2); error = '';
    } catch { error = 'Corregí el formato del borrador en Avanzado.'; }
  }
</script>

<fieldset disabled={deshabilitado}>
  {#if plan}
    <label>Título del plan<input value={plan.titulo} maxlength="200" onchange={e => editar(p => { p.titulo = e.currentTarget.value; })} /></label>
    <label>Límite de consultas a los agentes<input type="number" min="1" step="1" value={plan.politica.max_invocaciones} onchange={e => editar(p => { p.politica.max_invocaciones = e.currentTarget.valueAsNumber; })} /></label>
    <label>Fases que pueden correr juntas<input type="number" min="1" max="4" step="1" value={plan.politica.concurrencia_maxima_fases ?? 1} onchange={e => editar(p => { p.politica.concurrencia_maxima_fases = e.currentTarget.valueAsNumber; })} /></label>
    <label>Máximo de fases por confirmación<input type="number" min="1" step="1" value={plan.politica.max_fases_por_corrida ?? 1} onchange={e => editar(p => { p.politica.max_fases_por_corrida = e.currentTarget.valueAsNumber; })} /></label>
    <ol>{#each plan.tareas as t, i (t.id)}
      <li><h4>{t.id}</h4>
        <label>Resultado verificable<textarea rows="3" value={t.criterio} onchange={e => editar(p => { p.tareas[i].criterio = e.currentTarget.value; })}></textarea></label>
        <label>Depende de (identificadores separados por coma)<input value={t.depende_de.join(', ')} onchange={e => editar(p => { p.tareas[i].depende_de = e.currentTarget.value.split(',').map(x => x.trim()).filter(Boolean); })} /></label>
        <label>Agente<select value={t.variantes[0]?.agente} onchange={e => editar(p => cambiarAgente(p, t.id, e.currentTarget.value as Agente))}>{#each AGENTES as a}<option value={a}>{NOMBRE_AGENTE[a]}</option>{/each}</select></label>
        <label>Cuenta de esta fase<select value={t.cuenta ?? ''} onchange={e => editar(p => { p.tareas[i].cuenta = e.currentTarget.value || undefined; })}>
          <option value="">Cuenta del proveedor elegida en Roles</option>
          {#each cuentas.filter(c => c.proveedor === (t.variantes[0]?.agente === 'antigravity' ? 'agy' : t.variantes[0]?.agente)) as c}<option value={c.id}>{c.nombre} · {c.id}</option>{/each}
        </select></label>
        {#each t.variantes as v}<p>Archivos que puede editar · {resumirAlcance(v.manifiesto.authorized_files)}</p>{/each}
      </li>
    {/each}</ol>
  {:else}<p role="alert">Revisá el formato del plan en Avanzado.</p>{/if}
  <SeccionPagina titulo="Avanzado" plegable bind:abierta={avanzado}>
    <label>Plan completo (JSON)<textarea bind:value={texto} rows="12" spellcheck="false" oninput={() => error = ''}></textarea></label>
  </SeccionPagina>
  {#if error}<p role="alert">{error}</p>{/if}
</fieldset>

<style>
  fieldset, label { display:grid; gap:8px; min-width:0; }
  fieldset { padding:0; margin:0; border:0; gap:14px; font-size:14px; }
  h4, p { margin:0; overflow-wrap:anywhere; }
  ol { display:grid; gap:18px; margin:0; padding-inline-start:22px; }
  li label { margin-top:8px; }
  p { margin-top:8px; color:var(--txt2); line-height:1.5; }
  h4 { font:700 21px var(--titulo); }
  input, select, textarea {
    box-sizing:border-box; min-width:0; width:100%; padding:8px 10px; border:0;
    border-radius:8px; font:inherit; background:var(--hoy-suave); color:var(--txt);
  }
  textarea { resize:vertical; }
  :is(input,select,textarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  [role="alert"] { color:var(--hoy-rojo-texto); }
</style>
