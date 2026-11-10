<script>
  import { SvelteFlow, Background, Controls, MiniMap, SvelteFlowProvider } from '@xyflow/svelte';
  import '@xyflow/svelte/dist/style.css';
  import CosmicNode from './CosmicNode.svelte';
  import NumberedEdge from './NumberedEdge.svelte';
  import Camera from './UniverseCamera.svelte';
  import { nombreCorto } from '../universo/nombres.js';
  let { universo, galaxia, run, agente, onopen, onback, paso = null } = $props();
  let container;
  let mostrarMinimapa = $state(false);
  function semanticZoom(detail) {
    if (!detail?.event) return;
    const { viewport } = detail;
    if (viewport.zoom < 0.3 && galaxia) { onback(); return; }
    if (viewport.zoom < 1.65 || agente || !run) return;
    const rect = container.getBoundingClientRect();
    const x = (rect.width / 2 - viewport.x) / viewport.zoom, y = (rect.height / 2 - viewport.y) / viewport.zoom;
    const candidates = nodes.filter(n => !run || run.agentes.some(a => a.id === n.id));
    const nearest = candidates.sort((a,b) => Math.hypot(a.position.x + 120 - x, a.position.y + 50 - y) - Math.hypot(b.position.x + 120 - x, b.position.y + 50 - y))[0];
    if (nearest) onopen(nearest.id);
  }
  const nodeTypes = { galaxia: CosmicNode, sol: CosmicNode, planeta: CosmicNode, luna: CosmicNode, sandbox: CosmicNode };
  const edgeTypes = { numbered: NumberedEdge };
  const node = (id, kind, label, subtitle, estado, x, y, extra = {}) => ({ id, type: kind, position: { x, y }, ariaLabel: `${label}. ${subtitle}`, draggable: false, deletable: false, data: { kind, label, subtitle, estado, onopen: () => onopen(id), navegable: (kind === 'sol' && !!run?.agentes.some(a => a.id === id)) || kind === 'galaxia' || (kind === 'planeta' && id !== 'candidato' && !agente), ...extra } });
  const nodes = $derived.by(() => {
    if (agente) return [node(agente.id, 'planeta', agente.nombre, agente.rol, agente.estado, 350, 220, { chips: agente.lunas }), ...agente.lunas.map((l,i) => node(l.id, 'luna', l.nombre, `${l.tipo}${l.ejemplo ? ' · Ejemplo' : ''}`, 'pendiente', 170 + i * 260, 30))];
    if (run) {
      const sol = run.agentes.find(a => a.rol === 'Orquestador');
      return [node(sol?.id ?? 'fiber', 'sol', sol?.nombre ?? 'Orquestador', 'Orquestador · reglas Fiber', run.estado, 360, 170, { chips: sol?.lunas }),
      ...run.agentes.filter(a => a.rol !== 'Orquestador').map((a,i) => node(a.id, 'planeta', a.nombre, a.rol, a.estado, i === 0 ? 30 : 700, i === 2 ? 320 : 10, { chips: a.lunas })),
      node('sandbox', 'sandbox', 'Motor / sandbox', 'Pruebas deterministas', run.estado, 220, 530),
      node('candidato', 'planeta', 'Candidato', run.candidato?.slice(0,12) ?? 'Sin candidato', run.estado, 610, 530)];
    }
    if (galaxia) return galaxia.runs.map((r,i) => node(r.id, 'galaxia', nombreCorto(r.nombre, 'Misión'), 'Misión', r.estado, (i % 3) * 360, Math.floor(i / 3) * 260, { agents: r.agentes, renameKey: `run:${r.id}` }));
    return universo.galaxias.map((g,i) => node(g.id, 'galaxia', nombreCorto(g.nombre, 'Proyecto'), `${g.runs.length} misiones`, g.activa ? 'activo' : 'pendiente', (i % 2) * 360, Math.floor(i / 2) * 260, { agents: g.runs.at(-1)?.agentes ?? [], renameKey: `project:${g.id}` }));
  });
  const edges = $derived(agente ? agente.lunas.map(l => ({ id: l.id, source: agente.id, target: l.id, type: 'numbered', data: { numero: 'L', nombre: l.tipo, estado: 'pendiente' } })) : run ? run.fases.slice(0, paso === null ? undefined : paso + 1).map((f,i) => {
    const actor = run.agentes.find(a => a.nombre === f.agente && (/audit/i.test(f.rol ?? f.nombre) ? a.rol === 'Auditor independiente' : a.rol !== 'Auditor independiente'));
    return { id: f.id, source: run.agentes.find(a => a.rol === 'Orquestador')?.id ?? 'fiber', target: actor?.rol !== 'Orquestador' && actor ? actor.id : (/candidat/i.test(f.nombre) ? 'candidato' : 'sandbox'), type: 'numbered', data: { ...f, selected: paso === i, desplazamiento: i % 5 - 2 } };
  }) : []);
</script>
<div class="canvas-host" bind:this={container}><SvelteFlowProvider>
  <SvelteFlow {nodes} {edges} {nodeTypes} {edgeTypes} fitView fitViewOptions={{ maxZoom: 1, padding: 0.3 }} minZoom={0.12} maxZoom={2.5}
    onlyRenderVisibleElements nodesDraggable={false} nodesConnectable={false} edgesReconnectable={false} deleteKey={null}
    onnodeclick={({ node }) => onopen(node.id)} onmoveend={semanticZoom}
    ariaLabelConfig={{ 'controls.zoomIn.ariaLabel': 'Acercar', 'controls.zoomOut.ariaLabel': 'Alejar', 'controls.fitView.ariaLabel': 'Encuadrar', 'minimap.ariaLabel': 'Minimapa del lienzo', 'node.a11yDescription.default': 'Tab para recorrer nodos. Entrá con el botón Abrir detalle.', 'node.a11yDescription.keyboardDisabled': 'Tab para recorrer nodos. Entrá con el botón Abrir detalle.', 'edge.a11yDescription.default': 'Cable del flujo, solo lectura.' }}>
    <Background color="var(--canvas-dot)" gap={24} size={1}/>
    <Controls showInteractive={false}/>
    {#if mostrarMinimapa}<MiniMap pannable zoomable nodeColor="var(--text-muted)" maskColor="var(--minimap-mask)"/>{/if}
    <Camera identity={agente?.id ?? run?.id ?? galaxia?.id ?? 'universo'} />
  </SvelteFlow>
</SvelteFlowProvider><button class="minimap-toggle" aria-label={mostrarMinimapa ? 'Ocultar minimapa' : 'Mostrar minimapa'} aria-pressed={mostrarMinimapa} onclick={() => mostrarMinimapa = !mostrarMinimapa}>{mostrarMinimapa ? 'Ocultar mapa' : 'Minimapa'}</button></div>
