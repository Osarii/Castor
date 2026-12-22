<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { crearCiclo } from '../internet/ciclo';
  import { seguirVista, type AreaWeb } from '../internet/geometria';
  import { nombreElemento } from './edicionModelo';
  import { command, type Element } from './service';
  import { esEscape, libreDeAviso, lugarPagina, type Toque } from './vistaNativaModelo';

  /** La página de verdad, en el navegador de Quimera. Este componente solo le guarda el lugar. */
  let { project, titulo, tamano, enabled, selected, onselect, onescape, onerror }: {
    project: string; titulo: string; tamano: string; enabled: boolean; selected: Element | null;
    onselect: (e: Element, styles: unknown) => void; onescape: () => void; onerror: (e: string) => void;
  } = $props();
  let hoja: HTMLDivElement, tinta: HTMLSpanElement;
  let area = $state.raw<AreaWeb | null>(null), aviso = $state.raw<AreaWeb | null>(null), quieta = $state.raw<string | null>(null);
  let turno = 0, cerrada = false, visible = false;
  const id = untrack(() => project);
  const ciclo = crearCiclo<unknown>((_, datos) => command(id, 'layout', datos));
  const lugar = $derived(area && lugarPagina(libreDeAviso(area, aviso), tamano));
  const esperar = (ms: number) => new Promise<null>(r => setTimeout(() => r(null), ms));

  async function colocar(destino: ReturnType<typeof lugarPagina> | null) {
    const mio = ++turno;
    if (destino) {
      await ciclo.colocar({ visible: true, ...destino });
      visible = true;
      // La imagen se retira cuando la página ya está pintada, para que no parpadee.
      await esperar(120);
      if (mio === turno) quieta = null;
      return;
    }
    // Un menú va encima: la vista nativa los taparía. Queda su imagen mientras tanto.
    if (visible) {
      const foto = await Promise.race([command<{ image: string }>(id, 'still').catch(() => null), esperar(250)]);
      if (mio !== turno || cerrada) return;
      quieta = foto?.image ?? null;
    }
    visible = false;
    await ciclo.colocar({ visible: false });
  }
  $effect(() => {
    const destino = lugar;
    untrack(() => { void colocar(destino).catch(e => { if (!cerrada) onerror(String(e)); }); });
  });
  onMount(() => {
    const detener = seguirVista(hoja, siguiente => {
      if (JSON.stringify(siguiente) !== JSON.stringify(area)) area = siguiente;
    });
    return () => { detener(); cerrada = true; turno++; void ciclo.colocar({ visible: false }).catch(() => {}); };
  });

  // El aviso de actualización flota sobre la esquina de abajo.
  sondearVisible(() => {
    const r = document.querySelector('.actualizador')?.getBoundingClientRect();
    const siguiente = r ? { x: r.x, y: r.y, width: r.width, height: r.height } : null;
    if (JSON.stringify(siguiente) !== JSON.stringify(aviso)) aviso = siguiente;
  }, 1000);

  function marca() {
    const color = getComputedStyle(tinta);
    return { activo: enabled, selector: selected?.selector ?? null, nombre: selected ? nombreElemento(selected) : '', color: color.color, texto: color.backgroundColor };
  }
  async function preguntar() {
    const toque = await command<Toque>(id, 'mark', { mark: marca() });
    if (!toque || cerrada || !enabled) return;
    if (esEscape(toque)) { onescape(); return; }
    try {
      const r = await command<{ element: Element; styles: unknown }>(id, 'inspect', { point: toque });
      if (!cerrada && enabled) onselect(r.element, r.styles);
    } catch (e) { if (!cerrada) onerror(String(e)); }
  }
  sondearVisible(preguntar, 100, () => enabled);
  $effect(() => {
    if (!enabled) return;
    return () => { void command(id, 'mark', { mark: { activo: false } }).catch(() => {}); };
  });
</script>

<div class="hoja" bind:this={hoja} role="group" aria-label={titulo ? `Página del proyecto: ${titulo}` : 'Página del proyecto'}>
  <span class="tinta" bind:this={tinta} aria-hidden="true"></span>
  {#if quieta}<img src={`data:image/jpeg;base64,${quieta}`} alt="" />{/if}
</div>

<style>
  .hoja { position:relative; display:flex; justify-content:center; align-items:flex-start; inline-size:100%; block-size:100%; overflow:hidden; border-radius:12px; }
  .tinta { position:absolute; inline-size:0; block-size:0; color:var(--inspeccion); background:var(--sobre-inspeccion); }
  img { display:block; max-inline-size:100%; max-block-size:100%; border-radius:12px; }
</style>
