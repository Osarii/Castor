<script lang="ts">
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import { plegable } from '$lib/ui/transicion';
  import { nuevoPaso, type EntradaAutomatizacion, type Paso, type PasoCondicion, type PasoRepetir, type Operador } from './motor/modelo';
  import PasoArchivo from './PasoArchivo.svelte';
  import { contarPasos, cambia } from './motor/control';
  import PasoAgenteEditor from './PasoAgente.svelte';
  import PruebaPaso from './PruebaPaso.svelte';
  import ListaPasos from './ListaPasos.svelte';

  let { pasos = $bindable(), automatizacion, cuentas, ocupado, nivel = 0, enRepetir = false }: {
    pasos: Paso[]; automatizacion: EntradaAutomatizacion; cuentas: CuentaCodex[]; ocupado: boolean; nivel?: number; enRepetir?: boolean;
  } = $props();
  let tipo = $state('agente');
  const operadores: { valor: Operador; texto: string }[] = [
    { valor: 'igual', texto: 'Es igual' }, { valor: 'distinto', texto: 'No es igual' },
    { valor: 'contiene', texto: 'Contiene' }, { valor: 'no_contiene', texto: 'No contiene' },
    { valor: 'vacio', texto: 'Está vacío' }, { valor: 'no_vacio', texto: 'No está vacío' },
    { valor: 'mayor', texto: 'Mayor que' }, { valor: 'menor', texto: 'Menor que' }
  ];
  function agregar() {
    const base = { id: crypto.randomUUID(), nombre: null };
    if (tipo === 'condicion') pasos.push({ ...base, tipo, union: 'todas', reglas: [{ valor: '', operador: 'igual', comparar: '' }], si: [], no: [] });
    else if (tipo === 'archivo') pasos.push({ id: base.id, tipo, titulo: null, carpeta: '', nombre: '', contenido: '', reemplazar: false });
    else if (tipo === 'repetir') pasos.push({ ...base, tipo, lista: '', tope: 20, pasos: [] });
    else pasos.push(nuevoPaso(cuentas.find(c => c.elegida)?.id ?? null));
  }
  function mover(desde: number, hasta: number) {
    const copia = [...pasos];
    const [paso] = copia.splice(desde, 1);
    copia.splice(hasta, 0, paso);
    pasos = copia;
  }
  function usaCuota(p: Paso): boolean {
    return p.tipo === "agente" || [...(p.si ?? []), ...(p.no ?? []), ...(p.pasos ?? [])].some(usaCuota);
  }
  function nombreTipo(p: Paso) {
    return p.tipo === 'agente' ? 'Codex' : p.tipo === 'condicion' ? 'Condición' : p.tipo === 'archivo' ? 'Escribir un archivo' : p.tipo === 'repetir' ? 'Repetir' : 'Tipo no disponible';
  }
</script>

<ol class="pasos">
  {#each pasos as paso, i (paso)}
    <li class="auto-paso" aria-label={`Paso ${i+1}: ${nombreTipo(paso)}`}>
      <div class="auto-controles">
        <h4>Paso {i+1} · {nombreTipo(paso)}</h4>
        <span class="auto-relleno"></span>
        <button type="button" class="control-vista" aria-label={`Subir paso ${i+1}`} disabled={ocupado || i === 0} onclick={() => mover(i,i-1)}>Subir</button>
        <button type="button" class="control-vista" aria-label={`Bajar paso ${i+1}`} disabled={ocupado || i === pasos.length-1} onclick={() => mover(i,i+1)}>Bajar</button>
        <button type="button" class="control-vista" aria-label={`Quitar paso ${i+1}`} disabled={ocupado || (nivel === 0 && pasos.length === 1)} onclick={() => pasos.splice(i,1)}>Quitar</button>
      </div>
      {#if ['agente','condicion','repetir','archivo'].includes(paso.tipo)}
        {#if paso.tipo === 'archivo'}<label class="auto-campo">Nombre del paso (opcional)<input bind:value={paso.titulo} maxlength="120" /></label>
        {:else}<label class="auto-campo">Nombre del paso (opcional)<input bind:value={paso.nombre} maxlength="120" /></label>{/if}
        <p class="auto-meta seleccionable">Identificador: {paso.id || `paso_${i+1}`}</p>
        {#if paso.tipo === 'agente'}
          <PasoAgenteEditor bind:paso={pasos[i]} indice={i} {cuentas} />
        {:else if paso.tipo === 'archivo'}
          <PasoArchivo bind:paso={pasos[i]} />
        {:else if paso.tipo === 'condicion'}
          {@const p = paso as PasoCondicion}
          <label class="auto-campo">Cumplir reglas<select value={p.union ?? 'todas'} onchange={e => p.union = e.currentTarget.value as 'todas' | 'alguna'}>
            <option value="todas">Todas</option><option value="alguna">Alguna</option>
          </select></label>
          {#each p.reglas as regla, j}
            <label class="auto-campo">Valor<input bind:value={regla.valor} /></label>
            <label class="auto-campo">Comparación<select bind:value={regla.operador}>
              {#each operadores as op}<option value={op.valor}>{op.texto}</option>{/each}
            </select></label>
            {#if !['vacio','no_vacio'].includes(regla.operador)}
              <label class="auto-campo">Comparar con<input bind:value={regla.comparar} /></label>
            {/if}
            <button type="button" class="control-vista" disabled={p.reglas.length === 1} onclick={() => p.reglas.splice(j,1)}>Quitar regla</button>
          {/each}
          <button type="button" class="control-vista" onclick={() => p.reglas.push({ valor:'', operador:'igual', comparar:'' })}>Agregar regla</button>
          <div class="internos"><h4>Si se cumple</h4><ListaPasos bind:pasos={p.si} {automatizacion} {cuentas} {ocupado} nivel={nivel+1} {enRepetir} /></div>
          <div class="internos"><h4>Si no se cumple</h4><ListaPasos bind:pasos={p.no} {automatizacion} {cuentas} {ocupado} nivel={nivel+1} {enRepetir} /></div>
        {:else}
          {@const p = paso as PasoRepetir}
          <label class="auto-campo">Referencia a la lista<input bind:value={p.lista} placeholder={'{{disparador.archivos}}'} /></label>
          <label class="auto-campo">Máximo de elementos<input type="number" min="1" max="100" value={p.tope ?? 20} oninput={e => p.tope = e.currentTarget.valueAsNumber} /></label>
          <div class="internos"><h4>Por cada uno</h4><ListaPasos bind:pasos={p.pasos} {automatizacion} {cuentas} {ocupado} nivel={nivel+1} enRepetir /></div>
        {/if}
        {#if paso.tipo !== 'agente'}<p class="auto-meta seleccionable">Referencias: {'{{pasos.identificador.salida}}'}, {'{{pasos.identificador.salida.campo}}'} y {'{{disparador.archivos}}'}.</p>{/if}
        {#if enRepetir}<p class="auto-meta seleccionable">Podés usar {'{{elemento}}'}, {'{{elemento.campo}}'} y {'{{indice}}'}.</p>{/if}
        <details use:plegable>
          <summary>Si algo falla</summary>
          <label class="auto-campo">Volver a intentar<select value={paso.reintentos ?? 0} onchange={e => paso.reintentos = Number(e.currentTarget.value)}>
            {#each cambia(paso) ? [0] : [0,1,2,3] as n}<option value={n}>{n === 0 ? 'Nunca' : n}</option>{/each}
          </select></label>
          {#if paso.reintentos}
            <label class="auto-campo">Espera en segundos<input type="number" min="5" max="600" value={paso.espera_segundos ?? 5} oninput={e => paso.espera_segundos = e.currentTarget.valueAsNumber} /></label>
          {/if}
          <label class="auto-campo">Si falla<select value={paso.si_falla ?? 'detener'} onchange={e => paso.si_falla = e.currentTarget.value as 'detener' | 'seguir'}>
            <option value="detener">Detener</option><option value="seguir">Seguir</option>
          </select></label>
        </details>
        <PruebaPaso {automatizacion} pasoId={paso.id || `paso_${i+1}`} {ocupado} usaCuota={usaCuota(paso)} />
      {:else}
        <p class="auto-meta">Este paso se conserva tal como se guardó.</p>
      {/if}
    </li>
  {/each}
</ol>
{#if nivel <= 2}
  <div class="auto-controles agregar">
    <label class="auto-campo">Tipo de paso<select bind:value={tipo}>
      <option value="agente">Agente · Codex</option>
      <option value="archivo">Escribir un archivo</option>
      <option value="condicion">Condición</option><option value="repetir">Repetir</option>
    </select></label>
    <button type="button" class="control-vista" disabled={contarPasos(automatizacion.pasos) >= 20 || ocupado} onclick={agregar}>Agregar paso</button>
  </div>
{/if}

<style>
  .pasos { list-style:none; padding:0; margin:0; }
  li + li { margin-top:18px; }
  h4,p { margin:0; overflow-wrap:anywhere; }
  h4 { font-size:14px; }
  .internos { padding-inline-start:12px; display:grid; gap:8px; margin-block:8px; min-width:0; }
  .agregar { margin-block:8px; }
  .agregar label { flex:1; }
  details { min-width:0; }
  details[open] { display:grid; gap:7px; }
  .seleccionable { overflow-wrap:anywhere; }
</style>
