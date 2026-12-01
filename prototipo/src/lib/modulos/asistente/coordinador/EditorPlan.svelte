<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { resumirAlcance } from '$lib/modulos/persistente/alcance';
  import { AGENTES, NOMBRE_AGENTE, type Agente } from '$lib/util/rolesAgentes';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import type { CuentaCuota } from '$lib/modulos/cuotas/modelo';
  import { cambiarAgente } from './modelo';
  let { texto = $bindable(''), deshabilitado = false, cuentas }: { texto?: string; deshabilitado?: boolean; cuentas: CuentaCuota[] } = $props();
  let error = $state('');
  const plan = $derived.by(() => {
    try { const p = JSON.parse(texto); return p?.politica && Array.isArray(p.tareas) ? p as NuevoObjetivoInput : null; }
    catch { return null; }
  });
  function editar(cambio: (p: NuevoObjetivoInput) => NuevoObjetivoInput | void) {
    try {
      const p = JSON.parse(texto) as NuevoObjetivoInput;
      texto = JSON.stringify(cambio(p) || p, null, 2); error = '';
    } catch { error = 'Repara el formato del borrador en Edición avanzada para usar el formulario.'; }
  }
</script>

<fieldset disabled={deshabilitado}>
  {#if plan}
    <label>Título del plan<input value={plan.titulo} maxlength="200" onchange={e => editar(p => { p.titulo = e.currentTarget.value; })} /></label>
    <label>Presupuesto máximo de invocaciones<input type="number" min="1" step="1" value={plan.politica.max_invocaciones} onchange={e => editar(p => { p.politica.max_invocaciones = e.currentTarget.valueAsNumber; })} /></label>
    <label>Concurrencia de fases<input type="number" min="1" max="4" step="1" value={plan.politica.concurrencia_maxima_fases ?? 1} onchange={e => editar(p => { p.politica.concurrencia_maxima_fases = e.currentTarget.valueAsNumber; })} /></label>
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
        {#each t.variantes as v}<p>Escritura autorizada: {resumirAlcance(v.manifiesto.authorized_files)}</p>{/each}
      </li>
    {/each}</ol>
  {:else}<p transition:suave|global role="alert">El formato del plan no es válido. Revísalo en Edición avanzada.</p>{/if}
  <details use:plegable><summary>Edición avanzada del plan y los ámbitos</summary><label>Plan completo (JSON)<textarea bind:value={texto} rows="12" spellcheck="false"></textarea></label></details>
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
</fieldset>

<style>
  fieldset,label,li{display:grid;gap:.5rem;min-width:0}fieldset{padding:0;margin:0;border:0;gap:.75rem}h4,p{margin:0}ol{margin:0;padding-left:1.25rem}li{display:list-item;padding-block:.75rem}li label{margin-top:.5rem}p{font-size:var(--f-sec);color:var(--txt2);line-height:1.5;overflow-wrap:anywhere;margin-top:.5rem}h4{font-size:var(--f-cuerpo)}input,select,textarea{width:100%;padding:.6rem;border:1px solid var(--linea2);border-radius:var(--r-control);font:inherit;background:var(--campo);color:var(--txt)}textarea{resize:vertical}input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}summary{cursor:pointer;padding:.5rem 0}[role=alert]{color:var(--rojo)}
</style>
