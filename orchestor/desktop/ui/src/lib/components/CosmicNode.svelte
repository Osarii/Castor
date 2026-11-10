<script>
  import { onMount } from 'svelte';
  import { Handle, Position, useViewport } from '@xyflow/svelte';
  import Folder from '@lucide/svelte/icons/folder';
  import Workflow from '@lucide/svelte/icons/workflow';
  import Bot from '@lucide/svelte/icons/bot';
  import Wrench from '@lucide/svelte/icons/wrench';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Estado from './Estado.svelte';
  let { data } = $props();
  const viewport = useViewport();
  const distant = $derived(viewport.current.zoom < 0.55);
  let customName = $state('');
  onMount(() => { if (data.renameKey) customName = localStorage.getItem(`weir:name:${data.renameKey}`) ?? ''; });
  function rename() {
    const value = prompt('Nombre corto', customName || data.label)?.trim();
    if (!value) return;
    customName = value.slice(0, 48);
    localStorage.setItem(`weir:name:${data.renameKey}`, customName);
  }
</script>
<div class:project-frame={data.kind === 'galaxia'} class:agent-node={data.kind !== 'galaxia'} class:orchestrator={data.kind === 'sol'} class:distant class:live={data.estado === 'activo'}>
  <Handle type="target" position={Position.Left} />
  <div class="node-heading">
    <span class="node-icon" aria-hidden="true">{#if data.kind === 'galaxia'}<Folder size={16}/>{:else if data.kind === 'sol'}<Workflow size={18}/>{:else if data.subtitle?.includes('Auditor')}<ShieldCheck size={17}/>{:else if data.kind === 'sandbox'}<Wrench size={17}/>{:else}<Bot size={17}/>{/if}</span>
    <div class="node-copy"><strong>{customName || data.label}</strong><span>{data.subtitle}</span></div>
    <Estado valor={data.estado}/>
    {#if data.renameKey}<button class="nodrag nopan node-rename" aria-label={`Renombrar ${data.label}`} title="Renombrar" onclick={e => { e.stopPropagation(); rename(); }}><Pencil size={13}/></button>{/if}
  </div>
  {#if data.kind === 'galaxia' && !distant && data.agents?.length}<div class="frame-preview" aria-label="Agentes del proyecto">{#each data.agents.slice(0, 4) as a (a.id)}<span><Bot size={13}/>{a.nombre}</span>{/each}</div>{/if}
  {#if data.kind !== 'galaxia' && !distant && data.chips?.length}<div class="node-chips">{#each data.chips.slice(0, 4) as chip (chip.id)}<span>{chip.nombre}</span>{/each}</div>{/if}
  {#if data.navegable}<button class="nodrag nopan node-open" aria-label={`Abrir detalle de ${data.label}`} onclick={e => { e.stopPropagation(); data.onopen(); }}>Abrir detalle</button>{/if}
  <Handle type="source" position={Position.Right} />
</div>
