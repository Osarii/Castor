<script lang="ts">
  import {
    SvelteFlow, Background, BackgroundVariant, MiniMap, useSvelteFlow, getViewportForBounds,
    type Node, type Edge, type Viewport,
  } from '@xyflow/svelte';
  import { untrack } from 'svelte';
  import {
    nav, tema, proyectos, propuesta, alternarProyecto, cerrarProyecto,
    buscarProyecto, moverProyecto, crearDesdePropuesta, abrirEnLienzo,
  } from '$lib/estado';
  import type { Proyecto, Etapa } from '$lib/tipos';
  import {
    construir, limites, posEtapa, MARGEN, proyectoDeTarjeta,
    ANCHO_PROYECTO, ANCHO_ETAPA,
  } from './geometria';
  import Herramientas from './Herramientas.svelte';
  import NodoProyecto from './NodoProyecto.svelte';
  import NodoEtapa from './NodoEtapa.svelte';
  import MenuContexto from './MenuContexto.svelte';
  import { construirOpcionesMenu, type ContextoBlanco } from './menu';
  import './flujo.css';

  // Fuera de cualquier reactividad: Svelte Flow pide que nodeTypes no cambie.
  const nodeTypes = { proyecto: NodoProyecto, etapa: NodoEtapa };

  // $state.raw: Svelte Flow reemplaza los arreglos en vez de mutarlos (más rápido).
  let nodes = $state.raw<Node[]>([]);
  let edges = $state.raw<Edge[]>([]);
  let viewport = $state<Viewport>({ x: 0, y: 0, zoom: 1 });
  let ancho = $state(0), alto = $state(0);
  const pintados = new Set<string>(); // para animar solo los proyectos recién creados
  const { setViewport, zoomIn, zoomOut, setCenter } = useSvelteFlow();

  // Estado del menú contextual del lienzo
  let menu = $state<{
    abierto: boolean;
    x: number;
    y: number;
    blanco: ContextoBlanco;
  }>({
    abierto: false,
    x: 0,
    y: 0,
    blanco: { tipo: 'fondo' },
  });

  function cerrarMenu() {
    menu.abierto = false;
  }

  async function alCrearProyecto() {
    cerrarMenu();
    if (propuesta.fase !== 'lista' || !propuesta.datos) return;
    await crearDesdePropuesta();
    if (propuesta.datos?.proyecto?.id) {
      abrirEnLienzo(propuesta.datos.proyecto.id);
    }
  }

  function alAjustarVista() {
    cerrarMenu();
    encuadrar(nav.abierto, true);
  }

  function alCentrar() {
    cerrarMenu();
    if (nav.abierto) {
      const p = buscarProyecto(nav.abierto);
      if (p) {
        setCenter(p.x + ANCHO_PROYECTO / 2, p.y, { zoom: 1, duration: 400 });
        return;
      }
    }
    if (proyectos.lista.length) {
      const b = limites(proyectos.lista, null);
      setCenter(b.x + b.width / 2, b.y + b.height / 2, { zoom: 1, duration: 400 });
    } else {
      setCenter(0, 0, { zoom: 1, duration: 400 });
    }
  }

  function alAlternarProyecto(id: string) {
    cerrarMenu();
    alternarProyecto(id);
  }

  async function alVerEntrevista(p: Proyecto) {
    cerrarMenu();
    const idx = p.etapas.findIndex((e) => e.tipo === 'ENTREVISTA');
    if (idx === -1) return;
    if (nav.abierto !== p.id) {
      nav.abierto = p.id;
      await new Promise((r) => setTimeout(r, 200));
    }
    const pos = posEtapa(p, idx);
    setCenter(pos.x + ANCHO_ETAPA / 2, pos.y, { zoom: 1.05, duration: 500 });
  }

  async function alVerRequisitos(p: Proyecto) {
    cerrarMenu();
    const idx = p.etapas.findIndex((e) => e.tipo === 'REQUISITOS');
    if (idx === -1) return;
    if (nav.abierto !== p.id) {
      nav.abierto = p.id;
      await new Promise((r) => setTimeout(r, 200));
    }
    const pos = posEtapa(p, idx);
    setCenter(pos.x + ANCHO_ETAPA / 2, pos.y, { zoom: 1.05, duration: 500 });
  }

  function alCentrarEtapa(e: Etapa) {
    cerrarMenu();
    const n = nodes.find((nodo) => nodo.id === e.id);
    if (n) {
      setCenter(n.position.x + ANCHO_ETAPA / 2, n.position.y, { zoom: 1.05, duration: 400 });
    }
  }

  const opcionesMenu = $derived(
    menu.abierto
      ? construirOpcionesMenu({
          blanco: menu.blanco,
          propuesta,
          proyectoAbiertoId: nav.abierto,
          acciones: {
            crearProyecto: alCrearProyecto,
            ajustarVista: alAjustarVista,
            centrar: alCentrar,
            alternarProyecto: alAlternarProyecto,
            verEntrevista: alVerEntrevista,
            verRequisitos: alVerRequisitos,
            centrarEtapa: alCentrarEtapa,
          },
        })
      : []
  );

  function alContextoFondo({ event }: { event: MouseEvent }) {
    event.preventDefault();
    event.stopPropagation();
    menu = {
      abierto: true,
      x: event.clientX,
      y: event.clientY,
      blanco: { tipo: 'fondo' },
    };
  }

  function alContextoNodo({ node, event }: { node: Node; event: MouseEvent }) {
    event.preventDefault();
    event.stopPropagation();
    if (node.type === 'proyecto') {
      const p = buscarProyecto(proyectoDeTarjeta(node.id));
      if (p) {
        menu = {
          abierto: true,
          x: event.clientX,
          y: event.clientY,
          blanco: { tipo: 'proyecto', proyecto: p },
        };
      }
    } else if (node.type === 'etapa') {
      const e = node.data.e as Etapa;
      const p = proyectos.lista.find((pr) => pr.etapas.some((et) => et.id === e.id));
      menu = {
        abierto: true,
        x: event.clientX,
        y: event.clientY,
        blanco: { tipo: 'etapa', etapa: e, proyecto: p },
      };
    }
  }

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

<div
  class="flujo"
  class:hay-abierto={nav.abierto}
  bind:clientWidth={ancho}
  bind:clientHeight={alto}
  role="region"
  aria-label="Lienzo interactivo de proyectos"
  oncontextmenu={(e) => {
    e.preventDefault();
  }}
>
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
    onnodeclick={({ node }) => {
      cerrarMenu();
      if (node.type === 'proyecto') alternarProyecto(proyectoDeTarjeta(node.id));
    }}
    onpaneclick={() => {
      cerrarMenu();
      cerrarProyecto();
    }}
    onnodedrag={(e) => {
      cerrarMenu();
      alArrastrar(e);
    }}
    onnodedragstop={alSoltar}
    onpanecontextmenu={alContextoFondo}
    onnodecontextmenu={alContextoNodo}
  >
    <Background variant={BackgroundVariant.Dots} gap={24} size={1.6} />
    <MiniMap width={176} height={112} pannable zoomable nodeBorderRadius={6} />
  </SvelteFlow>

  <Herramientas
    zoom={Math.round(viewport.zoom * 100)}
    onalejar={() => { cerrarMenu(); zoomOut({ duration: 200 }); }}
    onacercar={() => { cerrarMenu(); zoomIn({ duration: 200 }); }}
    onencuadrar={() => { cerrarMenu(); encuadrar(nav.abierto); }}
  />

  {#if menu.abierto}
    <MenuContexto
      x={menu.x}
      y={menu.y}
      blanco={menu.blanco}
      opciones={opcionesMenu}
      oncerrar={cerrarMenu}
    />
  {/if}
</div>
