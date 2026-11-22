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
  <div class="barra"><div><h2>Tablero de tareas</h2><p>Revisa el estado, la última salida y los cambios del proyecto.</p></div><div class="herramientas"><button onclick={() => zoom = Math.max(.5, +(zoom - .1).toFixed(1))} aria-label="Alejar">Alejar</button><span>{Math.round(zoom * 100)} %</span><button onclick={() => zoom = Math.min(1.8, +(zoom + .1).toFixed(1))} aria-label="Acercar">Acercar</button><button onclick={() => { zoom = 1; x = 0; y = 0; }}>Centrar</button></div></div>
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="lienzo" role="group" aria-label="Tablero desplazable del proyecto" onpointerdown={(e) => { if (e.target === e.currentTarget) { e.currentTarget.setPointerCapture(e.pointerId); arrastre = { x: e.clientX, y: e.clientY }; } }} onpointermove={mover} onpointerup={() => arrastre = null} onpointercancel={() => arrastre = null}>
    {#if git}<div class="git" role="status" aria-label={`Git: rama ${git.rama}, ${git.cambios} cambios, ${git.adelante} adelante, ${git.atras} atrás`}>Git · {git.rama} · {git.cambios} cambios · adelante {git.adelante} · atrás {git.atras}</div>{/if}
    <div class="contenido" style:transform={`translate(${x}px, ${y}px) scale(${zoom})`}>
      <div class="tarjetas">
        {#each tareas as t (t.id)}<article class="agente" class:necesita={t.estado === 'necesita'}><div class="cabeza"><span class="estado {t.estado}">{t.estado === 'necesita' ? 'Te necesita' : t.estado === 'trabajando' ? 'Trabajando' : t.estado === 'hecha' ? 'Hecha' : t.estado === 'error' ? 'Error' : 'En reposo'}</span><span class="chip">{t.agente || 'Sin agente'}</span></div><h3>{t.titulo}</h3><p>{t.objetivo.avisos.at(-1) || t.objetivo.tareas.filter((fase) => !!fase.motivo).at(-1)?.motivo || 'Sin salida registrada todavía.'}</p><div class="acciones"><button class="abrir" onclick={() => irTarea(proyecto.id, t.id, 'chat')}>Abrir tarea</button>{#if t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}<button class="continuar" disabled={!!continuando} title="Inicia agentes reales y puede gastar cuota del agente" onclick={() => void continuar(t.id)}>{continuando === t.id ? 'Continuando…' : `Continuar · gastará cuota`}</button>{/if}</div></article>{:else}<div class="sin-tareas"><h3>Este proyecto aún no tiene tareas</h3><p>Pulsa + junto al proyecto para preparar una tarea en pausa.</p></div>{/each}
      </div>
      <div class="auxiliares"><article class="nota"><h3>Notas</h3>{#each notas as nota (nota.id)}<label>Nota<textarea bind:value={nota.texto} oninput={guardar} rows="3"></textarea></label>{/each}<button onclick={() => { notas = [...notas, { id: crypto.randomUUID(), texto: '' }]; guardar(); }}>Añadir nota</button></article>
        <article class="nota"><h3>Checklist</h3>{#each pasos as paso (paso.id)}<label class="check"><input type="checkbox" bind:checked={paso.hecho} onchange={guardar} />{paso.texto}</label>{/each}<form onsubmit={(e) => { e.preventDefault(); agregarPaso(); }}><input bind:value={nuevoPaso} aria-label="Nuevo paso" placeholder="Nuevo paso…" /><button type="submit">Añadir</button></form></article></div>
      <article class="kanban"><h3>Kanban</h3><form onsubmit={(e) => { e.preventDefault(); agregarKanban(); }}><input bind:value={nuevoKanban} aria-label="Nueva tarjeta kanban" placeholder="Nueva tarjeta…" /><button type="submit">Añadir</button></form><div class="columnas">{#each ['Por hacer','En curso','Hecho'] as columna}<section><h4>{columna}</h4>{#each kanban.filter((k) => k.columna === columna) as item (item.id)}<div class="kanban-item"><span>{item.texto}</span><select aria-label={`Mover ${item.texto}`} value={item.columna} onchange={(e) => { item.columna = e.currentTarget.value as Kanban['columna']; guardar(); }}><option>Por hacer</option><option>En curso</option><option>Hecho</option></select></div>{/each}</section>{/each}</div></article>
    </div>
  </div>
</section>

<style>
  .tablero{display:grid;gap:18px;min-height:0}.barra{display:flex;align-items:end;justify-content:space-between;gap:16px}.barra h2{font-size:23px}.barra p{margin:5px 0 0;color:var(--texto-secundario);font-size:14px}.herramientas{display:flex;align-items:center;gap:5px;flex-wrap:wrap;justify-content:flex-end}.herramientas button{min-width:36px;min-height:36px;padding:6px 9px;border-radius:7px;background:var(--superficie);border:1px solid var(--borde);font-size:13px}.herramientas button:hover{background:var(--superficie-hover)}.herramientas span{font:12px var(--mono);padding:0 5px}.lienzo{min-height:430px;overflow:auto;border:1px solid var(--borde);border-radius:12px;background:var(--superficie-secundaria);touch-action:pan-x pan-y;cursor:default}.lienzo:active{cursor:default}.contenido{width:100%;max-width:1120px;padding:20px;transform-origin:top left;display:grid;gap:16px}.tarjetas{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.agente,.nota,.kanban,.sin-tareas{min-width:0;padding:16px;background:var(--superficie);border:1px solid var(--borde);border-radius:10px}.cabeza,.acciones{display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap}.estado{font-size:13px;font-weight:700;color:var(--texto-secundario)}.estado.necesita{color:var(--atencion)}.estado.trabajando,.estado.hecha{color:var(--exito)}.estado.error{color:var(--error)}.chip{padding:4px 7px;background:var(--superficie-secundaria);border-radius:6px;font-size:12px;color:var(--texto-secundario)}h3{margin:12px 0 7px;font-size:17px}.agente p,.sin-tareas p{margin:0 0 14px;color:var(--texto-secundario);font-size:14px;line-height:1.5}.acciones{justify-content:flex-start}.acciones button,.nota button,.kanban button{min-height:38px;padding:7px 10px;border-radius:7px;background:var(--superficie-secundaria);font-size:13px;font-weight:650}.acciones .continuar{background:var(--marca-lima);color:#102b1e;border:1px solid var(--marca-lima)}.acciones .continuar{flex:1}.acciones .abrir{flex:none}.acciones .abrir{border:1px solid var(--borde)}.acciones button:disabled{opacity:.6}.auxiliares{display:grid;grid-template-columns:1fr 1fr;gap:12px}.nota h3,.kanban h3{margin:0 0 12px}.nota label{display:grid;gap:6px;font-size:13px}.nota textarea{width:100%;padding:9px;background:var(--superficie);border:1px solid var(--borde);border-radius:7px;color:var(--texto);font:inherit}.nota form,.kanban form{display:flex;gap:6px}.nota form input,.kanban form input{flex:1;min-width:0;padding:8px;background:var(--superficie);border:1px solid var(--borde);border-radius:7px;color:var(--texto)}.nota .check{display:flex;align-items:center;gap:8px;margin:7px 0;font-size:13px}.columnas{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin-top:12px}.columnas section{min-width:0;min-height:90px;padding:10px;background:var(--superficie-secundaria);border-radius:8px}.columnas h4{font-size:13px;margin:0 0 7px}.kanban-item{display:grid;gap:6px;padding:8px;margin:5px 0;background:var(--superficie);border-radius:7px;font-size:13px}.kanban-item select{min-width:0;max-width:100%;background:var(--superficie);color:var(--texto);border:1px solid var(--borde);border-radius:5px;font-size:12px}.git{position:absolute;left:16px;bottom:14px;z-index:2;max-width:calc(100% - 32px);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:7px 10px;background:var(--superficie);border:1px solid var(--borde);border-radius:7px;font:12px var(--mono);color:var(--texto-secundario);pointer-events:none}.lienzo{position:relative}.sin-tareas{grid-column:1/-1}.sin-tareas h3{margin-top:0}
  @media(max-width:900px){.tarjetas{grid-template-columns:1fr}.contenido{padding:14px}}
  @media(max-width:600px){.barra{align-items:flex-start;flex-direction:column}.herramientas{justify-content:flex-start}.auxiliares{grid-template-columns:1fr}.columnas{grid-template-columns:1fr}.lienzo{min-height:360px}.contenido{padding:12px}}
</style>
