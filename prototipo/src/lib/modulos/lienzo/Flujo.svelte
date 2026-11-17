<script lang="ts">
  import {
    SvelteFlow, Background, BackgroundVariant, MiniMap, useSvelteFlow, getViewportForBounds,
    type Node, type Edge, type Viewport,
  } from '@xyflow/svelte';
  import { untrack } from 'svelte';
  import { nav, tema, proyectos, alternarProyecto, cerrarProyecto, buscarProyecto, moverProyecto } from '$lib/estado';
  import type { Proyecto } from '$lib/tipos';
  import { construir, limites, posEtapa, MARGEN, proyectoDeTarjeta } from './geometria';
  import Herramientas from './Herramientas.svelte';
  import NodoProyecto from './NodoProyecto.svelte';
  import NodoEtapa from './NodoEtapa.svelte';
  import './flujo.css';

  // Fuera de cualquier reactividad: Svelte Flow pide que nodeTypes no cambie.
  const nodeTypes = { proyecto: NodoProyecto, etapa: NodoEtapa };

  // $state.raw: Svelte Flow reemplaza los arreglos en vez de mutarlos (más rápido).
  let nodes = $state.raw<Node[]>([]);
  let edges = $state.raw<Edge[]>([]);
  let viewport = $state<Viewport>({ x: 0, y: 0, zoom: 1 });
  let ancho = $state(0), alto = $state(0);
  const pintados = new Set<string>(); // para animar solo los proyectos recién creados
  const { setViewport, zoomIn, zoomOut } = useSvelteFlow();

  function encuadrar(abierto: string | null, animar = true) {
    if (!ancho || !alto || !proyectos.lista.length) return;
    const vp = getViewportForBounds(limites(proyectos.lista, abierto), ancho, alto, 0.35, abierto ? 1.05 : 1, MARGEN);
    setViewport(vp, { duration: animar ? 700 : 0 });
  }

  function reconstruir(abierto: string | null) {
    const lista = $state.snapshot(proyectos.lista) as Proyecto[];
    const nuevos = new Set(pintados.size ? lista.filter((p) => !pintados.has(p.id)).map((p) => p.id) : []);
    lista.forEach((p) => pintados.add(p.id));
    [nodes, edges] = construir(lista, abierto, nuevos);
  }

  // Reacciona al proyecto abierto y a la llegada de proyectos nuevos.
  let previo: string | null | undefined = undefined;
  let turno = 0;
  $effect(() => {
    const abierto = nav.abierto;
    void proyectos.lista.length;
    untrack(() => actualizar(abierto));
  });
  async function actualizar(abierto: string | null) {
    const mio = ++turno;
    const cambia = previo !== abierto;
    if (cambia && nodes.some((n) => n.type === 'etapa')) {
      // Primero se van las etapas del proyecto anterior…
      nodes = nodes.map((n) => (n.type === 'etapa' ? { ...n, class: 'etapa-nodo saliendo' } : n));
      edges = edges.map((e) => ({ ...e, class: e.class + ' saliendo' }));
      await new Promise((r) => setTimeout(r, 170));
      if (mio !== turno) return;
    }
    // …y luego llegan las del nuevo.
    const primera = previo === undefined;
    previo = abierto;
    reconstruir(abierto);
    if (cambia) encuadrar(abierto, !primera);
  }

  // Si cambia el tamaño de la ventana, vuelve a encuadrar lo que se veía.
  let tRes: ReturnType<typeof setTimeout>;
  $effect(() => {
    void ancho; void alto;
    clearTimeout(tRes);
    tRes = setTimeout(() => untrack(() => encuadrar(nav.abierto, false)), 150);
  });

  // Arrastrar la tarjeta de un proyecto abierto arrastra también sus etapas.
  function alArrastrar({ targetNode }: { targetNode: Node | null }) {
    if (targetNode?.type !== 'proyecto' || nav.abierto !== proyectoDeTarjeta(targetNode.id)) return;
    const p = buscarProyecto(nav.abierto);
    if (!p) return;
    const idx = new Map(p.etapas.map((e, i) => [e.id, i]));
    const pos = targetNode.position;
    nodes = nodes.map((n) => (idx.has(n.id) ? { ...n, position: posEtapa(pos, idx.get(n.id)!) } : n));
  }
  function alSoltar({ targetNode }: { targetNode: Node | null }) {
    if (targetNode?.type === 'proyecto') moverProyecto(proyectoDeTarjeta(targetNode.id), targetNode.position.x, targetNode.position.y);
  }
</script>

<div class="flujo" class:hay-abierto={nav.abierto} bind:clientWidth={ancho} bind:clientHeight={alto}>
  <SvelteFlow
    bind:nodes bind:edges bind:viewport
    {nodeTypes}
    forceColorMode={tema.actual}
    nodeOrigin={[0, 0.5]}
    minZoom={0.3} maxZoom={2}
    nodesConnectable={false}
    panOnScroll zoomOnDoubleClick={false}
    onlyRenderVisibleElements
    attributionPosition="bottom-right"
    onnodeclick={({ node }) => { if (node.type === 'proyecto') alternarProyecto(proyectoDeTarjeta(node.id)); }}
    onpaneclick={cerrarProyecto}
    onnodedrag={alArrastrar}
    onnodedragstop={alSoltar}
  >
    <Background variant={BackgroundVariant.Dots} gap={24} size={1.6} />
    <MiniMap width={176} height={112} pannable zoomable nodeBorderRadius={6} />
  </SvelteFlow>

  <Herramientas
    zoom={Math.round(viewport.zoom * 100)}
    onalejar={() => zoomOut({ duration: 200 })}
    onacercar={() => zoomIn({ duration: 200 })}
    onencuadrar={() => encuadrar(nav.abierto)}
  />
</div>
