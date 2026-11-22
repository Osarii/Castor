<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { irTarea, tareasVisibles, cargarTareas, chats } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { Proyecto } from '$lib/tipos';

  let { proyecto }: { proyecto: Proyecto } = $props();
  type Nota = { id: string; texto: string };
  type Paso = { id: string; texto: string; hecho: boolean };
  type Kanban = { id: string; texto: string; columna: 'Por hacer' | 'En curso' | 'Hecho' };
  let notas = $state<Nota[]>([]), pasos = $state<Paso[]>([]), kanban = $state<Kanban[]>([]);
  let nuevoPaso = $state(''), nuevoKanban = $state('');
  let zoom = $state(1), x = $state(0), y = $state(0);
  let arrastre = $state<{ x: number; y: number } | null>(null);
  let error = $state(''), continuando = $state('');
  let git = $state<{ rama: string; cambios: number; adelante: number; atras: number } | null>(null);
  const tareas = $derived(tareasVisibles().filter((t) => t.proyecto.id === proyecto.id));
  const clave = $derived(`castor:tablero:${proyecto.id}`);
  onMount(() => {
    try { const datos = JSON.parse(localStorage.getItem(clave) ?? '{}'); notas = datos.notas ?? []; pasos = datos.pasos ?? []; kanban = datos.kanban ?? []; }
    catch { /* Tablero vacío si no hay datos guardados. */ }
    const repo = proyecto.repo || chats.contextos[proyecto.id]?.repo;
    if (repo && '__TAURI_INTERNALS__' in window) void invoke<typeof git>('estado_git', { repo }).then((res) => { git = res; }).catch(() => { git = null; });
  });
  function guardar() {
    try { localStorage.setItem(clave, JSON.stringify({ notas: $state.snapshot(notas), pasos: $state.snapshot(pasos), kanban: $state.snapshot(kanban) })); }
    catch { error = 'No se pudieron guardar las notas de este tablero.'; }
  }
  function agregarPaso() { if (nuevoPaso.trim()) { pasos = [...pasos, { id: crypto.randomUUID(), texto: nuevoPaso.trim(), hecho: false }]; nuevoPaso = ''; guardar(); } }
  function agregarKanban() { if (nuevoKanban.trim()) { kanban = [...kanban, { id: crypto.randomUUID(), texto: nuevoKanban.trim(), columna: 'Por hacer' }]; nuevoKanban = ''; guardar(); } }
  async function continuar(id: string) {
    continuando = id; error = '';
    try { await servicioObjetivos.continuar(id, true); await cargarTareas(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { continuando = ''; }
  }
  function mover(e: PointerEvent) { if (arrastre) { x += e.clientX - arrastre.x; y += e.clientY - arrastre.y; arrastre = { x: e.clientX, y: e.clientY }; } }
</script>

<section class="tablero" aria-label={`Tablero de ${proyecto.nombre}`}>
  <div class="barra"><div><h2>Tablero</h2><p>Las tareas y sus agentes, en un solo espacio.</p></div><div class="herramientas"><button onclick={() => x -= 40} aria-label="Mover tablero a la izquierda">←</button><button onclick={() => y -= 40} aria-label="Mover tablero hacia arriba">↑</button><button onclick={() => y += 40} aria-label="Mover tablero hacia abajo">↓</button><button onclick={() => x += 40} aria-label="Mover tablero a la derecha">→</button><button onclick={() => zoom = Math.max(.5, +(zoom - .1).toFixed(1))} aria-label="Alejar">−</button><span>{Math.round(zoom * 100)} %</span><button onclick={() => zoom = Math.min(1.8, +(zoom + .1).toFixed(1))} aria-label="Acercar">+</button><button onclick={() => { zoom = 1; x = 0; y = 0; }}>Centrar</button></div></div>
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="lienzo" role="group" aria-label="Lienzo desplazable del proyecto" onpointerdown={(e) => { if (e.target === e.currentTarget) { e.currentTarget.setPointerCapture(e.pointerId); arrastre = { x: e.clientX, y: e.clientY }; } }} onpointermove={mover} onpointerup={() => arrastre = null} onpointercancel={() => arrastre = null}>
    {#if git}<div class="git" role="status" aria-label={`Git: rama ${git.rama}, ${git.cambios} cambios, ${git.adelante} adelante, ${git.atras} atrás`}>⑂ {git.rama} · {git.cambios} cambios · ↑{git.adelante} ↓{git.atras}</div>{/if}
    <div class="contenido" style:transform={`translate(${x}px, ${y}px) scale(${zoom})`}>
      <div class="tarjetas">
        {#each tareas as t (t.id)}<article class="agente" class:necesita={t.estado === 'necesita'}><div class="cabeza"><span class="estado {t.estado}">{t.estado === 'necesita' ? 'Te necesita' : t.estado === 'trabajando' ? 'Trabajando' : t.estado === 'hecha' ? 'Hecha' : t.estado === 'error' ? 'Error' : 'En reposo'}</span><span class="chip">{t.agente || 'Sin agente'}</span></div><h3>{t.titulo}</h3><p>{t.objetivo.avisos.at(-1) || t.objetivo.tareas.filter((fase) => !!fase.motivo).at(-1)?.motivo || 'Sin salida registrada todavía.'}</p><div class="acciones"><button onclick={() => irTarea(proyecto.id, t.id, 'chat')}>Abrir tarea</button>{#if t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}<button class="continuar" disabled={!!continuando} title="Inicia agentes reales y consume cuota" onclick={() => void continuar(t.id)}>{continuando === t.id ? 'Continuando…' : 'Continuar · consume cuota'}</button>{/if}</div></article>{:else}<div class="sin-tareas"><h3>Este proyecto aún no tiene tareas</h3><p>Pulsa + junto al proyecto para preparar una tarea en pausa.</p></div>{/each}
      </div>
      <div class="auxiliares"><article class="nota"><h3>Notas</h3>{#each notas as nota (nota.id)}<label>Nota<textarea bind:value={nota.texto} oninput={guardar} rows="3"></textarea></label>{/each}<button onclick={() => { notas = [...notas, { id: crypto.randomUUID(), texto: '' }]; guardar(); }}>Añadir nota</button></article>
        <article class="nota"><h3>Checklist</h3>{#each pasos as paso (paso.id)}<label class="check"><input type="checkbox" bind:checked={paso.hecho} onchange={guardar} />{paso.texto}</label>{/each}<form onsubmit={(e) => { e.preventDefault(); agregarPaso(); }}><input bind:value={nuevoPaso} aria-label="Nuevo paso" placeholder="Nuevo paso…" /><button type="submit">Añadir</button></form></article></div>
      <article class="kanban"><h3>Kanban</h3><form onsubmit={(e) => { e.preventDefault(); agregarKanban(); }}><input bind:value={nuevoKanban} aria-label="Nueva tarjeta kanban" placeholder="Nueva tarjeta…" /><button type="submit">Añadir</button></form><div class="columnas">{#each ['Por hacer','En curso','Hecho'] as columna}<section><h4>{columna}</h4>{#each kanban.filter((k) => k.columna === columna) as item (item.id)}<div class="kanban-item"><span>{item.texto}</span><select aria-label={`Mover ${item.texto}`} value={item.columna} onchange={(e) => { item.columna = e.currentTarget.value as Kanban['columna']; guardar(); }}><option>Por hacer</option><option>En curso</option><option>Hecho</option></select></div>{/each}</section>{/each}</div></article>
    </div>
  </div>
</section>

<style>
  .tablero{display:grid;gap:12px;min-height:650px}.barra{display:flex;align-items:center;justify-content:space-between;gap:12px}.barra h2{margin:0;font-size:23px}.barra p{margin:3px 0 0;color:var(--tx-2);font-size:13px}.herramientas{display:flex;align-items:center;gap:6px;white-space:nowrap}.herramientas button{padding:7px 10px;border-radius:7px;background:var(--bloque);border:1px solid var(--line)}.herramientas span{font:11px var(--mono)}.lienzo{min-height:580px;overflow:hidden;border:1px solid var(--line);border-radius:17px;background-color:var(--bg);background-image:radial-gradient(var(--dot) 1px,transparent 1px);background-size:20px 20px;touch-action:none;cursor:grab}.lienzo:active{cursor:grabbing}.contenido{width:900px;padding:34px;transform-origin:top left;display:grid;gap:20px}.tarjetas{display:grid;grid-template-columns:repeat(2,1fr);gap:14px}.agente,.nota,.kanban,.sin-tareas{padding:16px;background:var(--bloque);border:1px solid var(--line);border-radius:13px;box-shadow:var(--sombra-blq)}.agente.necesita{border-color:var(--ambar)}.cabeza,.acciones{display:flex;align-items:center;justify-content:space-between;gap:7px}.estado{font-size:11px;font-weight:700;color:var(--tx-3)}.estado.necesita{color:var(--ambar)}.estado.trabajando,.estado.hecha{color:var(--ac)}.estado.error{color:#bd554b}.chip{padding:3px 6px;background:var(--bloque-2);border-radius:6px;font-size:10px;color:var(--tx-2)}h3{margin:10px 0 7px;font-size:16px}.agente p,.sin-tareas p{min-height:35px;margin:0 0 13px;color:var(--tx-2);font-size:12px;line-height:1.4}.acciones{justify-content:flex-start}.acciones button,.nota button,.kanban button{padding:7px 9px;border-radius:7px;background:var(--bloque-2);font-size:12px;font-weight:700}.acciones .continuar{background:var(--lima);color:#0b2414}.acciones button:disabled{opacity:.6}.auxiliares{display:grid;grid-template-columns:1fr 1fr;gap:14px}.nota h3,.kanban h3{margin:0 0 12px}.nota label{display:grid;gap:4px;font-size:11px}.nota textarea{width:100%;padding:8px;background:var(--bloque-2);border:1px solid var(--line);border-radius:7px;color:var(--tx);font:inherit}.nota form,.kanban form{display:flex;gap:6px}.nota form input,.kanban form input{flex:1;min-width:0;padding:7px;background:var(--bloque-2);border:1px solid var(--line);border-radius:7px;color:var(--tx)}.nota .check{display:flex;align-items:center;gap:6px;margin:5px 0;font-size:12px}.columnas{display:grid;grid-template-columns:repeat(3,1fr);gap:8px;margin-top:12px}.columnas section{min-height:100px;padding:8px;background:var(--bloque-2);border-radius:8px}.columnas h4{font-size:11px;margin:0 0 7px}.kanban-item{display:grid;gap:6px;padding:8px;margin:5px 0;background:var(--bloque);border-radius:7px;font-size:12px}.kanban-item select{background:var(--bloque-2);color:var(--tx);border:1px solid var(--line);border-radius:5px;font-size:11px}button:focus-visible,input:focus-visible,textarea:focus-visible,select:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@media(max-width:720px){.barra{align-items:flex-start;flex-direction:column}.tablero{min-height:500px}.lienzo{min-height:470px}.contenido{width:700px}.tarjetas{grid-template-columns:repeat(2,1fr)}}
  .herramientas{flex-wrap:wrap}.lienzo{position:relative}.git{position:absolute;left:12px;bottom:12px;z-index:2;max-width:calc(100% - 24px);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:7px 10px;background:var(--isla);border:1px solid var(--line);border-radius:999px;box-shadow:var(--sombra-blq);font:11px var(--mono);color:var(--tx-2);pointer-events:none}
</style>
