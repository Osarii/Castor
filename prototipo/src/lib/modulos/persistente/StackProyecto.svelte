<script lang="ts">
  import { tick } from 'svelte';
  import type { CapaStack, CapaStackNombre, TecnologiaDetectada } from '$lib/servicios/vistaFases';
  import SelectorStack from './SelectorStack.svelte';
  import { CATALOGO_STACK, combinarFrontend, opcionesStack, separarFrontend, type OpcionSelectorStack } from './catalogoStack';
  import {
    CAPAS_STACK,
    detectarConflictosStack,
    elegirOpcionStack,
    etiquetaCapaStack,
    quitarCapaStack,
  } from './recomendacionesProyectoModelo';

  let { stack = $bindable(), recomendado, detectado, deshabilitado }: {
    stack: CapaStack[];
    recomendado: readonly CapaStack[];
    detectado: readonly TecnologiaDetectada[];
    deshabilitado: boolean;
  } = $props();

  let seccion: HTMLElement;
  const filas = $derived(detectarConflictosStack(stack, detectado));
  const faltantes = $derived(CAPAS_STACK.filter(capa => !stack.some(item => item.capa === capa)));
  const opcionesCapas = $derived(faltantes.map(capa => ({
    valor: capa,
    nombre: etiquetaCapaStack(capa),
    descripcion: '',
  })));

  function partes(item: CapaStack) {
    return item.capa === 'frontend'
      ? separarFrontend(item.tecnologia)
      : { base: item.tecnologia, animacion: '' };
  }

  function elegir(item: CapaStack, tecnologia: string, opcion: OpcionSelectorStack) {
    const sugerida = recomendado.find(o => o.capa === item.capa);
    stack = elegirOpcionStack(stack, item, tecnologia, opcion.descripcion, sugerida);
  }

  async function agregar(opcion: OpcionSelectorStack) {
    const capa = faltantes.find(capa => capa === opcion.valor);
    if (!capa) return;
    const sugerida = recomendado.find(item => item.capa === capa);
    const inicial = CATALOGO_STACK[capa][0];
    stack = [...stack, sugerida ?? { capa, tecnologia: inicial.nombre, motivo: inicial.descripcion }];
    await tick();
    seccion.querySelector<HTMLButtonElement>(`[data-capa="${capa}"] button`)?.focus();
  }

  async function quitar(capa: CapaStackNombre) {
    const indice = stack.findIndex(item => item.capa === capa);
    stack = quitarCapaStack(stack, capa);
    await tick();
    const botones = seccion.querySelectorAll<HTMLButtonElement>('.fila > .campo > button');
    (botones[indice] ?? seccion.querySelector<HTMLButtonElement>('.agregar button'))?.focus();
  }
</script>

<section aria-label="Stack recomendado" bind:this={seccion}>
  <h4>Stack recomendado</h4>
  {#if filas.length}
    <ul>
      {#each filas as item (item.capa)}
        {@const actual = partes(item)}
        {@const sugerida = recomendado.find(o => o.capa === item.capa)}
        {@const sugerencia = sugerida && partes(sugerida)}
        {@const etiqueta = etiquetaCapaStack(item.capa)}
        <li data-capa={item.capa} class:conflicto={item.conflicto}>
          <div class="fila">
            <div class="campo">
              <span class="capa">{etiqueta}</span>
              <SelectorStack
                {etiqueta}
                texto={actual.base}
                valor={actual.base}
                opciones={opcionesStack(item.capa, actual.base, sugerencia && {
                  valor: sugerencia.base, motivo: sugerida?.motivo ?? '',
                })}
                {deshabilitado}
                alElegir={opcion => elegir(item, combinarFrontend(opcion.valor, actual.animacion), opcion)}
              />
            </div>
            <button type="button" class="control-vista quitar" aria-label={`Quitar ${etiqueta}`}
              disabled={deshabilitado} onclick={() => void quitar(item.capa)}>Quitar</button>
          </div>
          {#if item.capa === 'frontend'}
            {@const animaciones = opcionesStack('animacion', actual.animacion, sugerencia?.animacion ? {
              valor: sugerencia.animacion, motivo: sugerida?.motivo ?? '',
            } : undefined).filter(o => o.valor === actual.animacion || [...combinarFrontend(actual.base, o.valor)].length <= 80)}
            {#if animaciones.length > 1}
              <div class="campo animacion">
                <span class="capa">Animación</span>
                <SelectorStack
                  etiqueta="Animación de frontend"
                  texto={actual.animacion || 'Sin complemento'}
                  valor={actual.animacion}
                  opciones={animaciones}
                  {deshabilitado}
                  alElegir={opcion => elegir(item, combinarFrontend(actual.base, opcion.valor), opcion)}
                />
              </div>
            {/if}
          {/if}
          {#if item.motivo}<p>{item.motivo}</p>{/if}
          {#if item.conflicto && item.detectado}
            <p class="aviso" role="status">Conflicto con lo que ya usa el proyecto ({item.detectado}).</p>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if faltantes.length}
    <div class="agregar">
      <SelectorStack etiqueta="Agregar capa" texto="Agregar capa" opciones={opcionesCapas}
        {deshabilitado} alElegir={opcion => void agregar(opcion)} />
    </div>
  {/if}
</section>

<style>
  section, ul { display: grid; gap: 6px; min-width: 0; }
  h4 { margin: 0; font-size: var(--f-sec); font-weight: 600; color: var(--txt2); }
  ul { margin: 0; padding: 0; list-style: none; }
  li {
    display: grid;
    gap: 4px;
    padding: 6px 8px;
    min-width: 0;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--panel);
  }
  li.conflicto { border-color: var(--ambar, var(--rojo)); }
  .fila { display: flex; align-items: end; gap: 6px; min-width: 0; }
  .campo { flex: 1; display: grid; gap: 3px; min-width: 0; }
  .capa { font-size: var(--f-etiqueta); font-weight: 600; color: var(--txt3); }
  .animacion, .agregar { justify-self: start; max-width: 100%; }
  .quitar { flex: none; padding-inline: 10px; font-size: var(--f-sec); }
  p { margin: 0; font-size: var(--f-etiqueta); line-height: 1.4; overflow-wrap: anywhere; color: var(--txt2); }
  .aviso { color: var(--ambar, var(--rojo)); font-weight: 600; }
</style>
