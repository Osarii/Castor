<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import SelectorAjuste from './SelectorAjuste.svelte';
  import Prisma from './dibujo/Prisma.svelte';
  import Camino from './dibujo/Camino.svelte';

  const nombres = { anthropic: 'Anthropic', openai: 'OpenAI', deepseek: 'DeepSeek', google: 'Google', openrouter: 'OpenRouter' };
  const usa: Partial<Record<Proveedor, string>> = { anthropic: 'Claude', openai: 'Codex', google: 'Gemini' };
  const estados = { valida: 'Sirve', invalida: 'No sirve', sin_probar: 'Sin probar' };
  type Proveedor = keyof typeof nombres;
  type Modo = 'suscripcion' | 'api_key' | 'automatico';
  type Fila = { proveedor: Proveedor; ultimos: string; estado: keyof typeof estados; modo: Modo };
  type Prueba = { fila: Fila; error?: string };
  const proveedores = Object.keys(nombres) as Proveedor[];

  const id = $props.id();
  let filas = $state<Fila[]>([]);
  let elegido = $state<Proveedor>();
  let llave = $state('');
  let editar = $state(false);
  let confirmar = $state(false);
  let ocupado = $state(false);
  let cargado = $state(false);
  let aviso = $state(''), error = $state('');
  let campo = $state<HTMLInputElement>(), boton = $state<HTMLButtonElement>();

  const malas = $derived(filas.filter(f => f.estado === 'invalida'));
  const proveedor = $derived(elegido ?? malas[0]?.proveedor ?? filas[0]?.proveedor ?? 'anthropic');
  const fila = $derived(filas.find(f => f.proveedor === proveedor));
  const conPlan = $derived(proveedor === 'anthropic' || proveedor === 'openai');

  async function operar(accion: () => Promise<void>) {
    ocupado = true; error = ''; aviso = '';
    try { await accion(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }
  const cargar = () => operar(async () => { filas = await invoke<Fila[]>('api_keys_listar'); cargado = true; });
  onMount(() => { void cargar(); });

  function elegir(p: Proveedor) { elegido = p; editar = false; confirmar = false; llave = ''; aviso = ''; error = ''; }
  async function abrir() { elegido = proveedor; llave = ''; editar = true; await tick(); campo?.focus(); }
  async function cerrar() { editar = false; llave = ''; await tick(); boton?.focus(); }
  const poner = (nueva: Fila) => { filas = [...filas.filter(f => f.proveedor !== nueva.proveedor), nueva]; };

  const probar = (p: Proveedor) => operar(async () => {
    const r = await invoke<Prueba>('api_key_probar', { proveedor: p });
    poner(r.fila);
    error = r.error ?? '';
    if (!error) aviso = `La llave de ${nombres[p]} sirve.`;
  });
  const guardar = (p: Proveedor) => operar(async () => {
    const r = await invoke<Prueba>('api_key_guardar', { proveedor: p, llave });
    poner(r.fila);
    await cerrar();
    error = r.error ?? '';
    if (!error) aviso = 'Llave guardada. Sirve.';
  });
  const eliminar = (p: Proveedor) => operar(async () => {
    await invoke('api_key_eliminar', { proveedor: p });
    filas = filas.filter(f => f.proveedor !== p);
    confirmar = false;
    aviso = 'Llave eliminada.';
  });
  const cambiarModo = (p: Proveedor, modo: Modo) => operar(async () => { poner(await invoke<Fila>('api_key_modo', { proveedor: p, modo })); });
</script>

{#snippet dibujo(ancho: number)}
  {#if !cargado}<div class="hueco">{#if ocupado}<CargaEscritorio mensaje="Consultando el llavero…" />{:else}<p>Sin datos para mostrar.</p>{/if}</div>
  {:else}
    {@const porFila = ancho < 560 ? 3 : 5}
    <div class="llaves" style:grid-template-columns="repeat({porFila},minmax(0,1fr))">
      {#each proveedores as p (p)}
        {@const f = filas.find(x => x.proveedor === p)}
        <button type="button" aria-pressed={proveedor === p} disabled={ocupado} onclick={() => elegir(p)}>
          <svg width="110" height="104" aria-hidden="true"><Prisma x={6} y={98} ancho={62} alto={f ? 72 : 22} d={30} hueca={!f} tono={f?.estado === 'invalida' ? 'rojo' : f?.estado === 'valida' ? 'lista' : 'pieza'} /></svg>
          <strong>{nombres[p]}</strong><span>{f ? `•••• ${f.ultimos}` : 'Sin llave'}</span><b class:rojo={f?.estado === 'invalida'}>{f ? estados[f.estado] : '—'}</b>
        </button>
      {/each}
      {#if porFila === 5}<svg class="piso" width={ancho} height="20" aria-hidden="true"><Camino puntos={[[8, 10], [ancho - 20, 10]]} tono={malas.length ? 'corte' : filas.some(f => f.estado === 'valida') ? 'luz' : 'quieto'} /></svg>{/if}
    </div>
  {/if}
{/snippet}

<PantallaAjuste {dibujo} encabezado="Llavero" ocupado={ocupado} mal={malas.length > 0} alerta={!cargado && !!error}
  titulo={!cargado ? (error ? 'No se pudo leer el llavero' : 'Leyendo tus llaves') : malas.length ? `La llave de ${nombres[malas[0].proveedor]} no sirve` : filas.length ? 'Tus llaves' : 'Sin llaves guardadas'}
  detalle={!cargado ? error || undefined : malas.length ? 'Reemplazala o usá tu suscripción.' : filas.length ? 'Se guardan en el llavero de esta compu.' : 'Son opcionales. Se guardan en el llavero de esta compu.'}
  estado={cargado ? (filas.length === 1 ? '1 guardada' : `${filas.length} guardadas`) : undefined}>
  {#snippet acciones()}{#if !cargado && error}<button type="button" class="aj-b grande" onclick={cargar}>Reintentar</button>{/if}{/snippet}
  {#if cargado}
    <LineaAjuste titulo={nombres[proveedor]} mal={fila?.estado === 'invalida'} detalle={`${usa[proveedor] ? `La usa ${usa[proveedor]}. ` : ''}${fila ? `Termina en ${fila.ultimos}. ${estados[fila.estado]}.` : 'Todavía no tiene llave.'}`}>
      {#snippet control(cid, ayuda)}
        {#if confirmar && fila}
          <button type="button" class="aj-b lleno" disabled={ocupado} onclick={() => eliminar(proveedor)}>Sí, eliminar</button>
          <button type="button" class="aj-b suelto" disabled={ocupado} onclick={() => confirmar = false}>Cancelar</button>
        {:else}
          {#if fila}
            <button type="button" class="aj-b suelto" disabled={ocupado || editar} onclick={() => { elegido = proveedor; confirmar = true; }}>Eliminar</button>
            <button type="button" class="aj-b" disabled={ocupado || editar} onclick={() => probar(proveedor)}>Probar</button>
          {/if}
          <button bind:this={boton} id={cid} aria-describedby={ayuda} type="button" class="aj-b" class:lleno={!fila || fila.estado === 'invalida'} disabled={ocupado || editar} aria-expanded={editar} aria-controls={`${id}-forma`} onclick={abrir}>{fila ? 'Reemplazar' : 'Agregar llave'}</button>
        {/if}
      {/snippet}
      <form id={`${id}-forma`} class="aj-forma" hidden={!editar} onsubmit={e => { e.preventDefault(); void guardar(proveedor); }}>
        <input bind:this={campo} class="aj-campo" type="password" aria-label={`API key de ${nombres[proveedor]}`} placeholder="API key" autocomplete="off" spellcheck={false} required disabled={ocupado} bind:value={llave}
          onkeydown={e => { if (e.key === 'Escape' && !ocupado) { e.stopPropagation(); void cerrar(); } }} />
        <button type="submit" class="aj-b lleno" disabled={ocupado || !llave.trim()}>Guardar y probar</button>
        <button type="button" class="aj-b suelto" disabled={ocupado} onclick={cerrar}>Cancelar</button>
      </form>
      {#if ocupado}<p class="aj-aviso" role="status">Un momento…</p>{/if}
      {#if aviso}<p class="aj-aviso" role="status">{aviso}</p>{/if}
      {#if error}<p class="aj-aviso mal" role="alert">{error}</p>{/if}
    </LineaAjuste>
    {#if fila}
      <LineaAjuste titulo="Con qué entra" detalle={fila.modo === 'automatico' ? 'Usa tu suscripción y, si hace falta, la llave.' : fila.modo === 'api_key' ? 'Usa la llave. El proveedor cobra por uso.' : conPlan ? 'Usa tu suscripción. La llave queda guardada sin usarse.' : 'La llave queda guardada sin usarse.'}>
        {#snippet control()}<SelectorAjuste etiqueta={`Con qué entra ${nombres[proveedor]}`} valor={fila.modo} disabled={ocupado} elegir={modo => cambiarModo(proveedor, modo)}
          opciones={conPlan ? [['suscripcion', 'Suscripción'], ['api_key', 'Llave'], ['automatico', 'Automático']] : [['suscripcion', 'Apagada'], ['api_key', 'Llave']]} />{/snippet}
      </LineaAjuste>
    {/if}
  {/if}
</PantallaAjuste>

<style>
  .hueco { display:grid; place-items:center; min-height:180px; color:var(--txt2); }
  .hueco p { margin:0; }
  .llaves { position:relative; display:grid; gap:18px 0; }
  .piso { position:absolute; left:0; top:106px; pointer-events:none; overflow:visible; }
  .llaves button { display:flex; flex-direction:column; align-items:flex-start; min-width:0; height:auto; padding:0 6px 6px; border-radius:0; font:400 15px/1.4 var(--sans); text-align:start; color:var(--txt2); }
  .llaves button > svg { display:block; margin:0 0 30px -6px; max-width:100%; overflow:visible; }
  .llaves strong { font-size:16px; font-weight:600; color:var(--txt); }
  .llaves b { padding:2px 0 5px; border-bottom:3px solid transparent; font:700 22px/1.15 var(--titulo); color:var(--hoy-titulo); }
  .llaves b.rojo { color:var(--hoy-rojo-texto); }
  .llaves button:hover b { border-color:var(--aj-hilo); }
  .llaves button[aria-pressed='true'] b { border-color:var(--hoy-titulo); }
  .llaves button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
</style>
