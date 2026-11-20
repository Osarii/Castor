<script lang="ts">
  import {
    SvelteFlow, Background, BackgroundVariant, MiniMap, useSvelteFlow, getViewportForBounds,
    type Node, type Viewport,
  } from '@xyflow/svelte';
  import { untrack } from 'svelte';
  import {
    nav, ir, tema, proyectos, propuesta, alternarProyecto,
    buscarProyecto, moverProyecto, crearDesdePropuesta, abrirEnLienzo, abrirHojaNuevo,
  } from '$lib/estado';
  import type { Proyecto } from '$lib/tipos';
  import {
    construir, limites, MARGEN, proyectoDeTarjeta,
  } from './geometria';
  import Herramientas from './Herramientas.svelte';
  import NodoProyecto from './NodoProyecto.svelte';
  import VistaProyecto from './VistaProyecto.svelte';
  import MenuContexto from './MenuContexto.svelte';
  import { construirOpcionesMenu, type ContextoBlanco } from './menu';
  import './flujo.css';

  // Fuera de cualquier reactividad: Svelte Flow pide que nodeTypes no cambie.
  const nodeTypes = { proyecto: NodoProyecto };

  // $state.raw: Svelte Flow reemplaza los arreglos en vez de mutarlos (más rápido).
  let nodes = $state.raw<Node[]>([]);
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
    encuadrar(true);
  }

  function alCentrar() {
    cerrarMenu();
    if (proyectos.lista.length) {
      const b = limites(proyectos.lista);
      setCenter(b.x + b.width / 2, b.y + b.height / 2, { zoom: 1, duration: 400 });
    } else {
      setCenter(0, 0, { zoom: 1, duration: 400 });
    }
  }

  function alAlternarProyecto(id: string) {
    cerrarMenu();
    alternarProyecto(id);
  }

  function alVerEntrevista(p: Proyecto) {
    cerrarMenu();
    nav.abierto = p.id;
  }

  function alVerRequisitos(p: Proyecto) {
    cerrarMenu();
    nav.abierto = p.id;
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
            nuevoTrabajo: () => { cerrarMenu(); ir('trabajos'); abrirHojaNuevo(); },
            irReuniones: () => { cerrarMenu(); ir('reuniones'); },
            alternarProyecto: alAlternarProyecto,
            verEntrevista: alVerEntrevista,
            verRequisitos: alVerRequisitos,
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
    }
  }

  function encuadrar(animar = true) {
    if (!ancho || !alto || !proyectos.lista.length) return;
    const vp = getViewportForBounds(limites(proyectos.lista), ancho, alto, 0.35, 1, MARGEN);
    setViewport(vp, { duration: animar ? 700 : 0 });
  }

  function reconstruir() {
    const lista = $state.snapshot(proyectos.lista) as Proyecto[];
    const nuevos = new Set(pintados.size ? lista.filter((p) => !pintados.has(p.id)).map((p) => p.id) : []);
    lista.forEach((p) => pintados.add(p.id));
    nodes = construir(lista, nuevos);
  }

  // Reacciona al proyecto abierto y a la llegada de proyectos nuevos.
  let previo = false;
  $effect(() => {
    void proyectos.lista.length;
    untrack(() => actualizar());
  });
  function actualizar() {
    const primera = !previo;
    previo = true;
    reconstruir();
    if (primera) encuadrar(false);
  }

  // Si cambia el tamaño de la ventana, vuelve a encuadrar lo que se veía.
  let tRes: ReturnType<typeof setTimeout>;
  $effect(() => {
    void ancho; void alto;
    clearTimeout(tRes);
    tRes = setTimeout(() => untrack(() => encuadrar(false)), 150);
  });

  function alSoltar({ targetNode }: { targetNode: Node | null }) {
    if (targetNode?.type === 'proyecto') moverProyecto(proyectoDeTarjeta(targetNode.id), targetNode.position.x, targetNode.position.y);
  }
</script>

<div
  class="flujo"
  bind:clientWidth={ancho}
  bind:clientHeight={alto}
  role="region"
  aria-label="Lienzo interactivo de proyectos"
  oncontextmenu={(e) => {
    e.preventDefault();
  }}
>
  <SvelteFlow
    bind:nodes bind:viewport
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
    onpaneclick={cerrarMenu}
    onnodedrag={cerrarMenu}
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
    onencuadrar={() => { cerrarMenu(); encuadrar(); }}
  />

  {#if nav.abierto}
    {@const pa = buscarProyecto(nav.abierto)}
    {#if pa}<VistaProyecto proyecto={pa} />{/if}
  {/if}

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
