<script lang="ts">
  import { authFde, cambiarCorreoEscritorio, cerrarSesionEscritorio, actualizarCorreoEscritorio, reenviarCorreoEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { estadoCorreo } from '$lib/estado/correo';
  import { inicialesCuenta } from '$lib/shell/navegacionModelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import Anillo from './dibujo/Anillo.svelte';
  import { seisLados } from './dibujo/piezas';

  const id = $props.id();
  const ocupado = $derived(authFde.guardandoCorreo || authFde.actualizandoCorreo);
  const usuario = $derived(authFde.usuario);
  const pendiente = $derived(usuario?.correoPendiente);
  // Sin confirmar también cuenta: el correo existe, pero no sirve todavía para recuperar la cuenta.
  const falta = $derived(!!usuario && (!!pendiente || !usuario.correo || usuario.correoConfirmado === false));
  let correo = $state('');
  let editando = $state(false);
  let campo = $state<HTMLInputElement>();
  $effect(() => { if (editando) campo?.focus(); });

  async function cambiar(e: SubmitEvent) {
    e.preventDefault();
    if (await cambiarCorreoEscritorio(correo)) { editando = false; correo = ''; }
  }
  const titulo = $derived(authFde.cargando && !usuario ? 'Leyendo tu cuenta' : !usuario ? 'Sin sesión iniciada'
    : pendiente ? 'Confirmá tu correo nuevo' : usuario.nombre || 'Tu cuenta');
  const detalle = $derived(!usuario ? undefined
    : pendiente ? `Mandamos un enlace a ${pendiente}. Mientras tanto seguís con ${usuario.correo || 'tu cuenta actual'}.`
    : 'Tu cuenta y lo que tiene conectado.');
</script>

{#snippet conexiones(ancho: number)}
  {@const chico = ancho < 560}
  {@const cx = chico ? ancho / 2 : 130}
  {@const cy = chico ? 124 : 145}
  <div class="plano" style:height={chico ? 'auto' : '290px'}>
    <svg width={ancho} height={chico ? 250 : 290} aria-hidden="true">
      <Anillo {cx} {cy} radio={chico ? 104 : 119} />
      {#if !chico}
        <Camino puntos={[[cx + 128, 92], [cx + 168, 52], [ancho - 12, 52]]} tono={usuario?.github ? 'luz' : 'quieto'} retraso={.9} />
        <Camino puntos={[[cx + 128, 198], [cx + 168, 238], [ancho - 12, 238]]} tono={!usuario ? 'quieto' : falta ? 'corte' : 'luz'} retraso={1.45} />
      {/if}
    </svg>
    <div class="figura" style:left="{cx}px" style:top="{cy}px" style:width={chico ? '194px' : '220px'}>
      <FiguraProyecto lados={usuario ? seisLados('lista', falta ? { 2: 'atencion' } : {}) : seisLados('pendiente')} cambia centro entra presenta="ajustes:cuenta" />
      <b>{usuario ? inicialesCuenta(usuario.nombre || usuario.github || '?').slice(0, 1) : '?'}</b>
    </div>
    <div class="dato" class:chico style:left="{cx + 186}px" style:top="12px"><strong>GitHub</strong><span>{usuario?.github ? `@${usuario.github} · así entrás` : 'Sin conectar en esta sesión'}</span></div>
    <div class="dato" class:chico style:left="{cx + 186}px" style:top="198px"><strong>Correo</strong><span class:rojo={falta} title={pendiente || usuario?.correo}>{pendiente ? `${pendiente} · sin confirmar` : usuario?.correo || 'Sin correo vinculado'}</span></div>
  </div>
{/snippet}

<PantallaAjuste {titulo} {detalle} encabezado="Conexiones" dibujo={conexiones} ocupado={authFde.cargando || ocupado}
  estado={!usuario ? undefined : falta ? estadoCorreo(usuario) : usuario.github ? 'Todo conectado' : 'Falta GitHub'} mal={falta}>
  {#snippet acciones()}
    {#if pendiente}
      <button type="button" class="aj-b grande lleno" disabled={ocupado} onclick={() => void actualizarCorreoEscritorio()}>{authFde.actualizandoCorreo ? 'Comprobando…' : 'Ya lo confirmé'}</button>
      <button type="button" class="aj-b grande" disabled={ocupado} onclick={() => void reenviarCorreoEscritorio()}>Mandar otra vez</button>
    {/if}
  {/snippet}
  <LineaAjuste titulo="Correo" detalle={`${usuario ? estadoCorreo(usuario) : 'Sin sesión iniciada'}. El actual se conserva hasta confirmar el cambio.`}>
    {#snippet control(cid, ayuda)}
      {#if !pendiente}<button type="button" class="aj-b suelto" disabled={ocupado} onclick={() => void actualizarCorreoEscritorio()}>{authFde.actualizandoCorreo ? 'Comprobando…' : 'Comprobar'}</button>{/if}
      <button id={cid} aria-describedby={ayuda} aria-expanded={editando} aria-controls={`${id}-forma`} type="button" class="aj-b" disabled={ocupado} onclick={() => editando = !editando}>{editando ? 'Cancelar' : usuario?.correo ? 'Cambiar' : 'Agregar'}</button>
    {/snippet}
    <form id={`${id}-forma`} class="aj-forma" hidden={!editando} onsubmit={cambiar}>
      <input class="aj-campo" type="email" autocomplete="email" required aria-label="Correo nuevo" aria-describedby={`${id}-nota`} placeholder="Correo nuevo" bind:this={campo} bind:value={correo} disabled={ocupado} />
      <button type="submit" class="aj-b lleno" disabled={ocupado}>{authFde.guardandoCorreo ? 'Enviando…' : 'Mandar confirmación'}</button>
      <p id={`${id}-nota`} class="aj-aviso nota">Puede que tengás que confirmarlo en los dos correos. Si la página del enlace no carga, volvé acá y tocá «Comprobar».</p>
    </form>
    {#if authFde.errorCorreo}<p class="aj-aviso mal" role="alert">{authFde.errorCorreo}</p>{/if}
    {#if authFde.mensajeCorreo}<p class="aj-aviso" role="status">{authFde.mensajeCorreo}</p>{/if}
  </LineaAjuste>
  <LineaAjuste titulo="Sesión" detalle={usuario?.github ? 'Para volver a entrar vas a necesitar GitHub.' : undefined}>
    {#snippet control(cid, ayuda)}
      <button id={cid} aria-describedby={ayuda} type="button" class="aj-b" disabled={ocupado || authFde.cerrandoSesion} onclick={() => void cerrarSesionEscritorio()}>{authFde.cerrandoSesion ? 'Cerrando sesión…' : 'Cerrar sesión'}</button>
    {/snippet}
    {#if authFde.error}<p class="aj-aviso mal" role="alert">{authFde.error}</p>{/if}
  </LineaAjuste>
</PantallaAjuste>

<style>
  .plano { position:relative; }
  svg { display:block; overflow:visible; }
  .figura { position:absolute; display:grid; place-items:center; transform:translate(-50%,-50%); }
  .figura > :global(*) { grid-area:1/1; }
  .figura b { font:700 72px/1 var(--titulo); color:var(--hoy-titulo); }
  .dato { position:absolute; right:12px; display:flex; flex-direction:column; gap:25px; min-width:0; }
  .dato strong { font-size:18px; font-weight:600; line-height:26px; }
  .dato span { overflow:hidden; font-size:15px; line-height:22px; color:var(--txt2); text-overflow:ellipsis; white-space:nowrap; }
  .dato span.rojo { color:var(--hoy-rojo-texto); }
  .dato.chico { position:static; gap:2px; margin-top:12px; }
  .dato.chico span { white-space:normal; overflow-wrap:anywhere; }
  .nota { flex-basis:100%; }
</style>
