<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { fotogramas } from '$lib/ui/movimiento';
  import { nombres, ventanas, type Proveedor } from '$lib/modulos/cuotas/modelo';
  import { estadoBloqueo } from '$lib/modulos/cerebro/cupos';
  import { ControlCupos } from '$lib/modulos/cerebro/controlCupos.svelte';
  import { cuentasPorProveedor } from '$lib/modulos/cerebro/herramientasModelo';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import SelectorAjuste from './SelectorAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import Prisma from './dibujo/Prisma.svelte';

  const id = $props.id();
  const proveedores = ['codex', 'claude', 'agy'] as const;
  // El motor cuenta el día en UTC.
  const renueva = new Date(Date.UTC(2026, 0, 1)).toLocaleTimeString('es-CR', { hour: 'numeric', minute: '2-digit' });
  const c = new ControlCupos(() => 'cupos');
  let visto = $state<Proveedor>();
  let editando = $state(false);
  onMount(() => { void c.ejecutar(() => c.actualizar()); return () => { c.montado = false; }; });

  const listas = $derived(Object.fromEntries(proveedores.map(p => [p, c.modelos[p].split(',').map(m => m.trim()).filter(Boolean)])) as Record<Proveedor, string[]>);
  const proveedor = $derived(visto ?? proveedores.find(p => listas[p].length) ?? 'codex');
  const escalones = $derived(listas[proveedor].slice(0, 8));
  const enEspera = $derived(c.estado ? Object.values(c.estado.cuentas).filter(x => x.bloqueo) : []);
  const espera = $derived([...new Set(enEspera.map(x => nombres[x.proveedor]))]);
  const titulo = $derived(!c.estado ? (c.error ? 'No se pudieron leer las reglas' : 'Leyendo tus reglas')
    : enEspera.length ? `${espera.join(' y ')} ${espera.length > 1 ? 'están' : 'está'} en espera`
    : c.usarEscalera ? 'Si uno falla, sube el siguiente' : 'Cada rol usa su modelo');
  const detalle = $derived(!c.estado ? undefined
    : enEspera.length === 1 ? `${estadoBloqueo(enEspera[0].bloqueo)} Si ya volvió, confirmalo abajo.`
    : enEspera.length ? 'Si alguna ya volvió, confirmala abajo.'
    : c.usarEscalera ? 'Quimera empieza por el modelo más barato y sube un escalón por intento.' : 'Con la escalera, Quimera empieza por el más barato y sube si falla.');
  const crecer = (nodo: SVGElement, orden: number) => {
    if (movimientoReducido()) return;
    const marcha = fotogramas(nodo as unknown as HTMLElement, [{ clipPath: 'inset(100% 0 0 0)' }, { clipPath: 'inset(0 0 0 0)' }], .5, 'expo.out', .15 + orden * .08);
    return { destroy: marcha.matar };
  };
</script>

{#snippet dibujo(ancho: number)}
  {@const n = Math.max(escalones.length, 0)}
  {#if !c.estado}
    <div class="hueco">{#if !c.error}<CargaEscritorio mensaje="Cargando reglas…" />{:else}<p>Sin datos para mostrar.</p>{/if}</div>
  {:else if !n}
    <div class="hueco"><p>{nombres[proveedor]} no tiene escalera. Usa siempre el modelo de cada rol.</p></div>
  {:else}
    {@const paso = ancho / n}
    {@const d = Math.min(40, paso * .22)}
    {@const w = paso - d - Math.min(16, paso * .08)}
    {@const alto = (i: number) => 40 + i * Math.min(46, 138 / Math.max(1, n - 1))}
    <svg width={ancho} height="250" aria-hidden="true">
      {#each escalones as modelo, i (`${proveedor}-${i}`)}
        <g use:crecer={i}><Prisma x={i * paso} y={248} ancho={w} alto={alto(i)} {d} hueca={!c.usarEscalera} tono={i ? 'pieza' : 'lista'} /></g>
        <text class:primero={!i && c.usarEscalera} x={i * paso + 12} y="236">{i + 1}</text>
      {/each}
      {#if c.usarEscalera && n > 1}
        <Camino retraso={1} puntos={[...escalones.flatMap((_, i): [number, number][] => {
          const y = 248 - alto(i) - d * .56 - 16;
          return i === n - 1 ? [[i * paso + 6, y], [ancho - 14, y]] : [[i * paso + (i ? 6 : 8), y], [(i + 1) * paso - 12, y]];
        })]} />
      {/if}
    </svg>
    <ol style:grid-template-columns="repeat({n},minmax(0,1fr))">{#each escalones as modelo, i (`${proveedor}-${i}`)}<li><strong title={modelo}>{modelo}</strong><span>{!i ? 'Primer intento' : i === n - 1 ? 'Último' : 'Si falla'}</span></li>{/each}</ol>
  {/if}
{/snippet}

<PantallaAjuste {titulo} {detalle} {dibujo} encabezado={`Escalera de ${nombres[proveedor]}`} ocupado={c.ocupado}
  estado={!c.estado ? undefined : c.usarEscalera ? 'Activa' : 'Apagada'}
  datos={c.estado ? [['Reservadas hoy', c.estado.config.diario ? `${c.estado.invocaciones.toLocaleString('es-CR')} de ${c.estado.config.diario.toLocaleString('es-CR')}` : c.estado.invocaciones.toLocaleString('es-CR')], ['En espera', enEspera.length ? `${enEspera.length} ${enEspera.length === 1 ? 'cuenta' : 'cuentas'}` : 'Ninguna']] : []}>
  {#snippet acciones()}
    {#if c.pendiente}
      <button type="submit" form={`${id}-reglas`} class="aj-b grande lleno" disabled={c.ocupado}>Guardar reglas</button>
      <button type="button" class="aj-b grande suelto" disabled={c.ocupado} onclick={() => c.descartar()}>Descartar</button>
    {:else}
      <SelectorAjuste etiqueta="Escalera que se muestra" valor={proveedor} opciones={proveedores.map(p => [p, nombres[p]] as const)} elegir={p => visto = p} />
    {/if}
  {/snippet}
  {#if c.error}<p class="aj-aviso mal" role="alert">{c.error} <button type="button" class="aj-b" disabled={c.ocupado} onclick={() => c.ejecutar(() => c.actualizar())}>Volver a leer</button></p>{/if}
  {#if c.mensaje}<p class="aj-aviso" role="status">{c.mensaje}</p>{/if}
  {#if c.estado}
    <form id={`${id}-reglas`} aria-label="Reglas de las próximas llamadas" onsubmit={e => { e.preventDefault(); void c.ejecutar(() => c.guardar()); }}>
      <LineaAjuste titulo="Usar la escalera" detalle="Apagada, cada rol usa siempre su modelo. Si falta cuota o sesión, el modelo no cambia.">
        {#snippet control(cid, ayuda)}
          {#if c.usarEscalera}<button type="button" class="aj-b suelto" aria-expanded={editando} aria-controls={`${id}-modelos`} onclick={() => editando = !editando}>{editando ? 'Cerrar' : 'Editar modelos'}</button>{/if}
          <input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" disabled={c.ocupado} bind:checked={c.usarEscalera} onchange={() => { if (c.usarEscalera && proveedores.every(p => !listas[p].length)) editando = true; }} />
        {/snippet}
        {#if c.usarEscalera && editando}
          <div class="modelos" id={`${id}-modelos`}>
            {#each proveedores as p (p)}<label>{nombres[p]}<input class="aj-campo" type="text" maxlength="1031" placeholder="Sin escalera" spellcheck="false" autocomplete="off" disabled={c.ocupado} bind:value={c.modelos[p]} onfocus={() => visto = p} /></label>{/each}
            <p class="aj-aviso">Entre 2 y 8 modelos por proveedor, separados por comas, del más barato al más caro.</p>
          </div>
        {/if}
      </LineaAjuste>
      <LineaAjuste titulo="Esperar el reinicio" detalle="Recuerda las cuentas sin cuota y no las usa hasta que vuelvan.">
        {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" disabled={c.ocupado} bind:checked={c.recordar} />{/snippet}
      </LineaAjuste>
      <LineaAjuste titulo="Tope de llamadas por día" detalle={`Vale para todos los proyectos y proveedores juntos. Se renueva a las ${renueva} Una llamada cuenta aunque falle al arrancar.`}>
        {#snippet control(cid, ayuda)}
          {#if c.usarTope}<input class="aj-campo tope" type="number" min="1" max="1000000" step="1" required aria-label="Llamadas por día" disabled={c.ocupado} bind:value={c.tope} />{/if}
          <input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" disabled={c.ocupado} bind:checked={c.usarTope} />
        {/snippet}
      </LineaAjuste>
    </form>
    <LineaAjuste titulo="Cuentas en espera" mal={!!c.bloqueo} detalle={c.clave ? estadoBloqueo(c.bloqueo) : c.cuentas.length ? 'Elegí una cuenta para ver si puede seguir.' : c.ocupado ? 'Leyendo cuentas…' : c.cuentasLeidas ? 'No hay cuentas todavía.' : 'No se pudieron leer las cuentas.'}>
      {#snippet control(cid, ayuda)}
        {#if c.cuentas.length}
          <select id={cid} aria-describedby={ayuda} class="aj-campo" disabled={c.ocupado} value={c.seleccion} onchange={e => { c.seleccion = e.currentTarget.value; void c.ejecutar(() => c.identificar()); }}>
            {#each c.cuentas as x (`${x.proveedor}:${x.id}`)}<option value={`${x.proveedor}:${x.id}`}>{nombres[x.proveedor]} · {x.nombre}</option>{/each}
          </select>
          {#if c.cuenta?.proveedor === 'codex' && c.clave}<button type="button" class="aj-b" disabled={c.ocupado} onclick={() => c.ejecutar(() => c.identificar(true))}>Consultar cuota</button>{/if}
        {:else if !c.ocupado}<button type="button" class="aj-b" onclick={() => c.ejecutar(() => c.actualizar())}>Volver a leer</button>{/if}
      {/snippet}
      {#if c.lectura}
        {#if c.lectura.motivo}<p class="aj-aviso">{c.lectura.motivo}</p>{/if}
        <p class="aj-aviso">{ventanas(c.lectura).map(v => v.tokensLocales !== null ? `${v.nombre === 'Sesión' ? 'Últimas 5 horas' : 'Últimos 7 días'}: ${v.tokensLocales.toLocaleString('es-CR')} tokens en esta compu` : `${v.nombre === 'Sesión' ? '5 horas' : 'Semana'}: ${v.restante === null ? v.motivo.toLowerCase() : `queda ${v.restante} %`}${v.reinicio === 'Sin dato' ? '' : `, se reinicia ${v.reinicio}`}`).join(' · ')}</p>
      {/if}
      {#if c.clave && c.cuenta && c.cuenta.proveedor !== 'codex'}<p class="aj-aviso">Quimera todavía no puede comprobar sola si {nombres[c.cuenta.proveedor]} volvió.</p>{/if}
      {#if c.bloqueo}
        <div class="aj-forma"><label class="acepto"><input type="checkbox" disabled={c.ocupado} bind:checked={c.confirmado} />Comprobé que esta cuenta volvió a tener cuota</label>
          <button type="button" class="aj-b lleno" disabled={c.ocupado || !c.confirmado} onclick={() => c.ejecutar(() => c.confirmar())}>Ya volvió la cuota</button></div>
      {/if}
    </LineaAjuste>
    <LineaAjuste titulo="Llamadas registradas" detalle={proveedores.map(p => {
      const r = cuentasPorProveedor(p, c.cuentas, c.estado!);
      return `${nombres[p]}: ${c.consumo ? (c.consumo.find(g => g.clave === p)?.recibos.length ?? 0).toLocaleString('es-CR') : 'sin dato'}${c.cuentasLeidas ? ` en ${r.cuentas} ${r.cuentas === 1 ? 'cuenta' : 'cuentas'}` : ''}${r.bloqueos ? `, ${r.bloqueos} en espera` : ''}`;
    }).join(' · ')}>
      {#snippet control(cid, ayuda)}<button id={cid} aria-describedby={ayuda} type="button" class="aj-b suelto" disabled={c.ocupado || c.pendiente} title={c.pendiente ? 'Guardá o descartá los cambios primero' : undefined} onclick={() => c.ejecutar(() => c.actualizar())}>Actualizar</button>{/snippet}
    </LineaAjuste>
    <p class="aj-nota">Estas reglas valen para las fases de todos los proyectos en esta compu. Cuando una cuenta en espera vuelve, usá Continuar en Tareas.</p>
  {/if}
</PantallaAjuste>

<style>
  .hueco { display:grid; place-items:center; min-height:180px; color:var(--txt2); text-align:center; }
  .hueco p { margin:0; }
  svg { display:block; overflow:visible; }
  text { fill:var(--txt2); font:700 26px var(--titulo); }
  text.primero { fill:var(--hoy-sobre-lleno); }
  ol { display:grid; margin:10px 0 0; padding:0; list-style:none; }
  li { min-width:0; padding-inline-end:10px; }
  li strong { display:block; overflow:hidden; font-size:16px; font-weight:600; text-overflow:ellipsis; white-space:nowrap; }
  li span { font-size:14px; color:var(--txt2); }
  form { border-bottom:1px solid var(--aj-raya); }
  .modelos { display:grid; gap:10px; max-width:640px; padding:10px 0 4px; }
  .modelos label { display:grid; grid-template-columns:80px minmax(0,1fr); align-items:center; gap:10px; font-size:14px; color:var(--txt2); }
  .tope { width:104px; text-align:end; }
  select { max-width:230px; }
  .acepto { display:flex; align-items:center; gap:9px; font-size:14px; }
</style>
