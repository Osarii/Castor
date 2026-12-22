<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy, untrack } from 'svelte';
  import type { Element } from './service';
  import { armarEdicion, avisoIguales, nombreElemento, pedidoAlAgente, textoPropio, type Edicion, type Muestra } from './edicionModelo';
  import { colorHex, visualGroups } from './visualStyles';

  let { elemento, bloqueado, pedido = $bindable(), alProbar, alGuardar, alPedir, alAnotar, alPendiente }: {
    elemento: Element | null; bloqueado: boolean; pedido: string;
    alProbar: (edicion: Edicion | null) => Promise<Muestra | null>;
    alGuardar: (edicion: Edicion, muestra: Muestra) => Promise<string | null>;
    alPedir: () => void; alAnotar: () => void; alPendiente: (pendiente: boolean) => void;
  } = $props();
  let texto = $state(''), estilos = $state<Record<string, string>>({}), muestra = $state<Muestra | null>(null);
  let aviso = $state(''), guardando = $state(false);
  const edicion = $derived(elemento ? armarEdicion(elemento, texto, estilos) : null);
  const propio = $derived(textoPropio(elemento));
  const iguales = $derived(edicion ? avisoIguales(muestra) : '');
  const opciones: Record<string, string[]> = {
    layout: ['block', 'inline', 'inline-block', 'flex', 'grid', 'none'],
    direction: ['row', 'column', 'row-reverse', 'column-reverse'],
    justify: ['flex-start', 'center', 'flex-end', 'space-between', 'space-around', 'space-evenly'],
    align: ['stretch', 'flex-start', 'center', 'flex-end', 'baseline'],
  };
  let identidad = '';
  $effect(() => {
    const actual = elemento ? `${elemento.node}:${elemento.selector}` : '';
    untrack(() => {
      if (actual === identidad) return;
      identidad = actual;
      texto = textoPropio(elemento) ?? '';
      estilos = {}; muestra = null; aviso = '';
    });
  });
  $effect(() => alPendiente(!!edicion));

  // La página muestra siempre lo último: mientras una muestra viaja, las del medio se saltan.
  let reloj: ReturnType<typeof setTimeout> | undefined, viajando: Promise<void> | null = null, probada = '';
  async function probar() {
    clearTimeout(reloj);
    while (viajando) await viajando;
    const clave = edicion ? JSON.stringify(edicion) : '';
    if (clave === probada) return;
    probada = clave;
    const enviada = edicion;
    viajando = alProbar(enviada).then(r => {
      muestra = r?.invalido ? null : r;
      aviso = r?.invalido ? 'Ese valor no sirve. Revisalo, por ejemplo: 16px.' : '';
    }).catch(e => { muestra = null; aviso = String(e); }).finally(() => { viajando = null; });
    await viajando;
  }
  function cambiar() {
    clearTimeout(reloj);
    reloj = setTimeout(() => void probar(), 220);
  }
  function poner(nombre: string, valor: string) { estilos = { ...estilos, [nombre]: valor }; cambiar(); }
  function descartar() { texto = propio ?? ''; estilos = {}; void probar(); }
  async function guardar() {
    if (guardando) return;
    guardando = true;
    try {
      await probar();
      if (!edicion || !muestra) return;
      const motivo = await alGuardar(edicion, muestra);
      if (motivo) {
        aviso = `${motivo}. Se lo podés pedir a Quimera acá abajo.`;
        if (!pedido.trim()) pedido = pedidoAlAgente(edicion);
      } else { probada = ''; }
    } catch (e) { aviso = String(e); } finally { guardando = false; }
  }
  onDestroy(() => { clearTimeout(reloj); alPendiente(false); });
</script>

{#snippet campo(nombre: string, etiqueta: string, tipo: string)}
  {@const valor = estilos[nombre] ?? elemento?.computed[nombre] ?? ''}
  <label class="fila"><span>{etiqueta}</span>
    {#if tipo === 'color'}
      <span class="muestra"><span style:background-color={valor || 'transparent'}></span><input type="color" aria-label="Elegir color: {etiqueta}" value={colorHex(valor)} disabled={guardando} oninput={e => poner(nombre, e.currentTarget.value)} /></span>
    {/if}
    {#if opciones[tipo]}
      <select aria-label={etiqueta} value={valor} disabled={guardando} onchange={e => poner(nombre, e.currentTarget.value)}>
        {#if !opciones[tipo].includes(valor)}<option value={valor}>{valor || 'Sin definir'}</option>{/if}
        {#each opciones[tipo] as o (o)}<option value={o}>{o}</option>{/each}
      </select>
    {:else}<input aria-label={etiqueta} value={valor} maxlength="200" spellcheck="false" disabled={guardando} oninput={e => poner(nombre, e.currentTarget.value)} />{/if}
  </label>
{/snippet}

{#if !elemento}
  <h2>Tocá lo que querés cambiar</h2>
  <p>Elegí un texto, un botón o una imagen de la página. Los cambios se ven al instante y se guardan cuando vos digás.</p>
{:else}
  <h2>{nombreElemento(elemento)}</h2>
  {#if propio !== null}
    <label>Texto<textarea bind:value={texto} rows={propio.length > 60 ? 4 : 2} maxlength="2000" disabled={guardando} oninput={cambiar}
      onkeydown={e => { if (e.key === 'Enter') { e.preventDefault(); if (edicion) void guardar(); } }}></textarea></label>
  {/if}
  <div class="estilos">
    {@render campo('color', 'Color', 'color')}
    {@render campo('background-color', 'Fondo', 'color')}
    {@render campo('font-size', 'Letra', 'text')}
    {@render campo('font-weight', 'Grosor', 'text')}
    {@render campo('padding', 'Relleno', 'text')}
    {@render campo('border-radius', 'Esquinas', 'text')}
  </div>
  <details use:plegable><summary>Más estilos</summary>
    <div class="estilos">
      {#each visualGroups as grupo (grupo.title)}
        {#each grupo.fields.filter(([n]) => !['color', 'background-color', 'font-size', 'font-weight', 'padding', 'border-radius'].includes(n)) as [n, etiqueta, tipo] (n)}{@render campo(n, etiqueta, tipo)}{/each}
      {/each}
    </div>
  </details>
  {#if aviso}<p role="alert" class="aviso-editor">{aviso}</p>{:else if iguales}<p role="status">{iguales}</p>{/if}
  <div class="acciones-diseno">
    <button type="button" class="control-vista primaria-vista" use:relleno disabled={bloqueado || guardando || !edicion} onclick={() => void guardar()}>{guardando ? 'Guardando…' : 'Guardar cambio'}</button>
    {#if edicion}<button type="button" class="control-vista fantasma" disabled={guardando} onclick={descartar}>Descartar</button>{/if}
  </div>
  <h3>¿Algo más grande?</h3>
  <label class="oculta-etiqueta"><span>Qué querés que cambie Quimera</span>
    <textarea bind:value={pedido} rows="3" maxlength="8000" placeholder="Contale a Quimera qué querés cambiar"></textarea></label>
  <div class="acciones-diseno">
    <button type="button" class="control-vista" disabled={bloqueado || !pedido.trim()} onclick={alPedir}>Pedir a Quimera</button>
    <button type="button" class="control-vista fantasma" disabled={bloqueado || !pedido.trim()} onclick={alAnotar}>Dejar anotado</button>
  </div>
{/if}

<style>
  .estilos { display:grid; gap:6px; margin-top:12px; }
  .fila.fila { display:grid; grid-template-columns:84px auto minmax(0, 1fr); align-items:center; gap:8px; margin:0; }
  .fila > span:first-child { color:var(--txt2); font-weight:500; }
  .fila > :is(input, select):not([type='color']) { grid-column:2 / -1; }
  .fila:has(.muestra) > input { grid-column:3; }
  .muestra { position:relative; inline-size:34px; block-size:34px; overflow:hidden; border-radius:10px; background:repeating-conic-gradient(var(--panel-2) 0% 25%, var(--blanco-tecnico) 0% 50%) 50% / 8px 8px; }
  .muestra > span { position:absolute; inset:0; }
  .muestra > input { position:absolute; inset:0; inline-size:100%; block-size:100%; opacity:0; }
  .muestra:focus-within { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .aviso-editor.aviso-editor { color:var(--hoy-rojo-texto); }
  h3 { margin:26px 0 0; color:var(--hoy-titulo); font-size:15px; font-weight:650; }
  .oculta-etiqueta.oculta-etiqueta { margin-top:8px; }
  .oculta-etiqueta > span { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); }
</style>
