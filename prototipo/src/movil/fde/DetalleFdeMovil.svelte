<script lang="ts">
  import { onDestroy } from 'svelte';
  import { estaEnLinea, reintentarConexion } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';
  import {
    etiquetaEmpresario,
    etiquetaEstadoLanzamiento,
    etiquetaEstadoTrabajo,
    etiquetaTomadoPorTi,
  } from '$lib/util/estadosTrabajo';
  import { MAX_TITULO_TRABAJO } from '$lib/util/tituloSolicitud';
  import {
    aceptarTrabajoFdeActual,
    cargarDatosFde,
    cargarUltimoLanzamientoFde,
    crearLanzamientoFde,
    enviarInstruccionFde,
    fde,
    renombrarTrabajoFdeActual,
    trabajoSeleccionadoFde,
  } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let { onvolver }: { onvolver: () => void } = $props();

  type Reconocedor = {
    lang: string;
    continuous: boolean;
    interimResults: boolean;
    onresult: ((e: { results: ArrayLike<{ 0: { transcript: string } }> }) => void) | null;
    onerror: (() => void) | null;
    onend: (() => void) | null;
    start(): void;
    stop(): void;
  };

  const trabajo = $derived(trabajoSeleccionadoFde());
  const enLinea = $derived(estaEnLinea());
  const esFdeAsignado = $derived(
    Boolean(trabajo?.fde_id && sesion.perfil?.id && trabajo.fde_id === sesion.perfil.id)
  );
  let texto = $state('');
  let enviando = $state(false);
  let aceptando = $state(false);
  let editandoTitulo = $state(false);
  let nuevoTitulo = $state('');
  let guardandoTitulo = $state(false);
  let errorTitulo = $state<string | null>(null);

  let abriendoLanzar = $state(false);
  let objetivoLanzar = $state('');
  let errorLanzar = $state<string | null>(null);

  $effect(() => {
    const id = trabajo?.id;
    if (id) void cargarUltimoLanzamientoFde(id);
  });

  function abrirLanzar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    objetivoLanzar = (trabajo.resumen || trabajo.titulo || '').slice(0, 1200);
    errorLanzar = null;
    abriendoLanzar = true;
  }

  async function enviarLanzamiento(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || !sesion.perfil?.id || fde.lanzando || !enLinea) return;
    const limpio = objetivoLanzar.trim();
    if (limpio.length < 1 || limpio.length > 1200) {
      errorLanzar = 'El objetivo debe tener entre 1 y 1200 caracteres.';
      return;
    }
    errorLanzar = null;
    const origen = trabajo.empresario_id === trabajo.fde_id ? 'proyecto_propio' : 'trabajo';
    const creado = await crearLanzamientoFde(trabajo.id, sesion.perfil.id, limpio, origen);
    if (creado) {
      abriendoLanzar = false;
    } else {
      errorLanzar = fde.error ?? 'No se pudo crear el lanzamiento.';
    }
  }

  function iniciarRenombrar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    nuevoTitulo = trabajo.titulo;
    errorTitulo = null;
    editandoTitulo = true;
  }

  function cancelarRenombrar() {
    editandoTitulo = false;
    errorTitulo = null;
  }

  async function guardarTitulo(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || guardandoTitulo || !enLinea) return;
    guardandoTitulo = true;
    errorTitulo = null;
    const res = await renombrarTrabajoFdeActual(trabajo.id, nuevoTitulo);
    guardandoTitulo = false;
    if (res.ok) {
      editandoTitulo = false;
    } else {
      errorTitulo = res.error;
    }
  }
  let dictando = $state(false);
  let usoVoz = $state(false);
  let avisoVoz = $state<string | null>(null);
  let reconocedor: Reconocedor | null = null;

  function detenerDictado() {
    if (reconocedor) {
      try { reconocedor.stop(); } catch { /* sin acción */ }
      reconocedor = null;
    }
    dictando = false;
  }

  function alternarDictado() {
    if (!enLinea) return;
    if (dictando) { detenerDictado(); return; }
    const w = typeof window !== 'undefined' ? (window as unknown as {
      SpeechRecognition?: new () => Reconocedor;
      webkitSpeechRecognition?: new () => Reconocedor;
    }) : null;
    const Ctor = w?.SpeechRecognition ?? w?.webkitSpeechRecognition;
    if (!Ctor) {
      avisoVoz = 'Tu navegador no admite dictado por voz. Puedes escribir tu instrucción aquí.';
      return;
    }
    avisoVoz = null;
    try {
      const rec = new Ctor();
      rec.lang = 'es-ES';
      rec.continuous = false;
      rec.interimResults = true;
      rec.onresult = (e) => {
        let out = '';
        for (let i = 0; i < e.results.length; i++) out += e.results[i][0].transcript;
        texto = out.trim();
        usoVoz = true;
      };
      rec.onerror = () => { avisoVoz = 'No se pudo escuchar el micrófono.'; dictando = false; };
      rec.onend = () => { dictando = false; reconocedor = null; };
      reconocedor = rec;
      dictando = true;
      rec.start();
    } catch {
      avisoVoz = 'No se pudo iniciar el dictado por voz.';
      dictando = false;
    }
  }

  async function aceptar() {
    if (!trabajo || !sesion.perfil?.id || aceptando || !enLinea) return;
    aceptando = true;
    await aceptarTrabajoFdeActual(trabajo.id, sesion.perfil.id);
    aceptando = false;
  }

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || !texto.trim() || enviando || !enLinea) return;
    detenerDictado();
    enviando = true;
    const ok = await enviarInstruccionFde(trabajo.id, texto, usoVoz ? 'voz' : 'texto');
    enviando = false;
    if (ok) {
      texto = '';
      usoVoz = false;
    }
  }

  onDestroy(() => detenerDictado());
</script>

{#if trabajo}
  <section class="movil-card det">
    <button type="button" class="volver" onclick={onvolver}>
      <Icono nombre="atras" />Volver a trabajos
    </button>

    <div class="meta-emp">
      <span class="mono">{etiquetaEmpresario(trabajo.empresario_nombre, trabajo.empresario_negocio)}</span>
      <span class="mono">{etiquetaEstadoTrabajo(trabajo.estado)}</span>
    </div>
    {#if editandoTitulo}
      <form class="renombrar-form" onsubmit={guardarTitulo}>
        <label for="fde-renombrar-input" class="sr-only">Nuevo título del trabajo</label>
        <input
          id="fde-renombrar-input"
          type="text"
          maxlength={MAX_TITULO_TRABAJO}
          bind:value={nuevoTitulo}
          disabled={guardandoTitulo}
        />
        <div class="renombrar-acciones">
          <button type="submit" class="btn-ren-ok" disabled={guardandoTitulo || !enLinea}>
            {guardandoTitulo ? 'Guardando…' : 'Guardar'}
          </button>
          <button type="button" class="btn-ren-cancel" onclick={cancelarRenombrar} disabled={guardandoTitulo}>
            Cancelar
          </button>
        </div>
        {#if errorTitulo}
          <p class="renombrar-err" role="alert">{errorTitulo}</p>
        {/if}
      </form>
    {:else}
      <div class="titulo-row">
        <h1 class="movil-h1">{trabajo.titulo}</h1>
        {#if esFdeAsignado}
          <button
            type="button"
            class="btn-renombrar"
            disabled={!enLinea}
            onclick={iniciarRenombrar}
          >
            Renombrar
          </button>
        {/if}
      </div>
    {/if}
    <p class="movil-sub">{trabajo.resumen}</p>
    <p class="mono">
      Reparaciones automáticas: {trabajo.reparaciones} de 3 usadas{#if trabajo.estado === 'pausado'} · Pausado{/if}
    </p>

    {#if !trabajo.fde_id}
      <button
        type="button"
        class="movil-cta"
        style="margin-top:0.75rem"
        disabled={aceptando || !enLinea}
        onclick={() => void aceptar()}
      >
        {aceptando ? 'Aceptando…' : 'Aceptar'}
      </button>
    {:else}
      <div class="tomado-pill">
        <Icono nombre="hecho" />
        <span>{etiquetaTomadoPorTi(trabajo.estado)}</span>
      </div>
    {/if}

    {#if fde.ultimoLanzamiento && fde.ultimoLanzamiento.trabajo_id === trabajo.id}
      <div class="lanz-estado" role="status">
        <span class="mono">Último lanzamiento: {etiquetaEstadoLanzamiento(fde.ultimoLanzamiento.estado)}</span>
        {#if fde.ultimoLanzamiento.error}
          <p class="renombrar-err">{fde.ultimoLanzamiento.error}</p>
        {/if}
      </div>
    {/if}

    {#if esFdeAsignado}
      {#if abriendoLanzar}
        <div class="lanz-fondo" role="presentation" onclick={() => (abriendoLanzar = false)}></div>
        <div class="lanz-hoja" role="dialog" aria-modal="true" aria-labelledby="fde-lanzar-titulo">
        <form class="renombrar-form" onsubmit={enviarLanzamiento}>
          <h2 id="fde-lanzar-titulo">Nueva tarea</h2>
          <label for="fde-lanzar-obj" class="mono">¿Qué querés lograr? (1–1200 caracteres)</label>
          <textarea
            id="fde-lanzar-obj"
            rows="4"
            maxlength={1200}
            bind:value={objetivoLanzar}
            disabled={fde.lanzando}
            required
          ></textarea>
          <div class="lanz-trabajo"><strong>Trabajo</strong><span>{trabajo.titulo}</span></div>
          <div class="renombrar-acciones">
            <button type="submit" class="btn-ren-ok" disabled={fde.lanzando || !enLinea}>
              {fde.lanzando ? 'Lanzando…' : 'Confirmar lanzamiento'}
            </button>
            <button type="button" class="btn-ren-cancel" onclick={() => (abriendoLanzar = false)} disabled={fde.lanzando}>
              Cancelar
            </button>
          </div>
          {#if errorLanzar}
            <p class="renombrar-err" role="alert">{errorLanzar}</p>
          {/if}
        </form>
        </div>
      {:else}
        <button type="button" class="movil-cta" style="margin-top:0.5rem" disabled={!enLinea} onclick={abrirLanzar}>
          Lanzar con Castor
        </button>
      {/if}
    {/if}

    <div class="lt">
      <div class="lt-cab">
        <h2>Línea de tiempo</h2>
        <span class="mono">{fde.eventos.length} eventos</span>
      </div>

      {#if fde.eventos.length === 0}
        <p class="movil-sub">Aún no hay eventos registrados para este trabajo.</p>
      {:else}
        <ol class="cards-lt">
          {#each fde.eventos as ev (ev.id)}
            <li>
              <div class="ev-top">
                <strong>{ev.tipo}</strong>
                <span class="mono">{new Date(ev.creado).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' })}</span>
              </div>
              <p>{ev.texto}</p>
            </li>
          {/each}
        </ol>
      {/if}
    </div>

    <div class="caja-wrap">
      {#if !enLinea}
        <div class="solo-lectura">
          <span>Sin conexión · solo lectura.</span>
          <button
            type="button"
            class="btn-reintentar"
            onclick={() => void reintentarConexion(() => (sesion.perfil?.id ? cargarDatosFde(sesion.perfil.id) : undefined))}
          >
            Reintentar
          </button>
        </div>
      {:else}
        {#if dictando}
          <div class="esc">
            <span class="mono">Escuchando… tu audio no se comparte</span>
            <Ondas n={44} semilla={11} pista="fde" alto={24} />
          </div>
        {/if}

        <form class="caja" onsubmit={enviar}>
          <button
            type="button"
            class="btn-mic"
            class:on={dictando}
            aria-label={dictando ? 'Detener dictado' : 'Dictar instrucción'}
            onclick={alternarDictado}
          >
            <Icono nombre={dictando ? 'micOff' : 'mic'} />
          </button>

          <label for="fde-inst" class="sr-only">Escribe o dicta una instrucción</label>
          <input id="fde-inst" type="text" placeholder="Escribe o dicta una instrucción…" bind:value={texto} />

          <button type="submit" class="btn-send" aria-label="Enviar" disabled={enviando || !texto.trim()}>
            <Icono nombre="enviar" />
          </button>
        </form>

        {#if avisoVoz}
          <p class="aviso-voz" role="status">{avisoVoz}</p>
        {/if}
      {/if}
    </div>
  </section>
{/if}

<style>
  .det { display: grid; gap: 8px; }
  .det { background: var(--m-caja, var(--panel)); color: var(--m-texto, var(--txt)); }
  .meta-emp { display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap; }
  .tomado-pill {
    margin-top: 8px; min-height: 44px; padding: 10px 14px; border-radius: 13px;
    background: var(--prif); color: var(--pri);
    display: flex; align-items: center; justify-content: center; gap: 8px; font-weight: 600; font-size: 0.84375rem;
  }
  :global([data-theme='dark']) .tomado-pill { color: var(--pri-t); }
  .btn-reintentar {
    min-height: 36px; padding: 0 12px; border-radius: 9px;
    background: var(--panel); color: var(--txt); font-weight: 600; font-size: 0.78125rem;
  }
  .solo-lectura {
    display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap;
    margin: 0; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem;
  }
  .volver {
    display: inline-flex; align-items: center; gap: 6px;
    min-height: 44px; color: var(--txt2); font-size: 0.84375rem; font-weight: 600; justify-self: start;
  }
  .lt { margin-top: 10px; display: grid; gap: 8px; }
  .lt-cab { display: flex; justify-content: space-between; align-items: center; }
  .lt-cab h2 { font-size: 0.96875rem; margin: 0; }
  .cards-lt {
    list-style: none; padding: 0 0 0 12px; margin: 0;
    border-left: 2px solid var(--linea2); display: grid; gap: 8px;
  }
  .cards-lt li {
    padding: 10px 12px; border-radius: 13px; background: var(--panel-2);
    border: 1px solid var(--linea); display: grid; gap: 4px;
  }
  .ev-top { display: flex; justify-content: space-between; gap: 8px; font-size: 0.78125rem; }
  .cards-lt p { margin: 0; font-size: 0.84375rem; color: var(--txt2); }

  .caja-wrap { margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--linea); display: grid; gap: 8px; }
  .solo-lectura { margin: 0; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem; }
  .esc { padding: 8px 10px; border-radius: 11px; background: var(--prif); display: grid; gap: 4px; }
  .caja { display: flex; gap: 8px; align-items: center; }
  .caja input {
    flex: 1; min-width: 0; min-height: 44px; padding: 0 12px;
    border-radius: 12px; border: 1px solid var(--linea2); background: var(--panel-2); color: var(--txt);
  }
  .btn-mic, .btn-send { width: 44px; height: 44px; border-radius: 12px; display: grid; place-items: center; flex: none; }
  .btn-mic { background: var(--panel-2); border: 1px solid var(--linea2); color: var(--txt2); }
  .btn-mic.on { background: var(--rojo); color: var(--bg); border-color: transparent; }
  .btn-send { background: var(--pri); color: var(--sobre-pri); }
  .btn-send:disabled { opacity: 0.45; cursor: not-allowed; }
  .aviso-voz { margin: 0; font-size: 0.78125rem; color: var(--txt2); }
  .titulo-row { display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; }
  .titulo-row .movil-h1 { flex: 1; min-width: 0; }
  .btn-renombrar {
    flex: none; min-height: 32px; padding: 0 10px; border-radius: 9px;
    background: var(--panel-2); border: 1px solid var(--linea2);
    color: var(--txt2); font-size: 0.75rem; font-weight: 600;
  }
  .btn-renombrar:disabled { opacity: 0.5; cursor: not-allowed; }
  .renombrar-form { display: grid; gap: 8px; margin: 4px 0; }
  .lanz-fondo { position: fixed; inset: 0; z-index: 40; background: color-mix(in srgb, var(--txt) 45%, transparent); }
  .lanz-hoja { position: fixed; z-index: 41; left: 50%; bottom: 0; transform: translateX(-50%); width: min(480px, 100%); margin: 0; padding: 20px 18px calc(24px + env(safe-area-inset-bottom)); border-radius: 28px 28px 0 0; background: var(--m-caja); box-shadow: var(--sombra-panel); }
  .lanz-hoja .renombrar-form { gap: 14px; }
  .lanz-hoja h2 { margin: 0; font-size: 1.375rem; }
  .lanz-trabajo { display: grid; gap: 3px; padding: 13px 14px; border-radius: 15px; background: var(--m-elevado); font-size: 0.8125rem; }
  .lanz-trabajo span { color: var(--m-suave, var(--txt2)); }
  .renombrar-form input, .renombrar-form textarea {
    width: 100%; min-height: 44px; padding: 10px 12px; border-radius: 11px;
    border: 1px solid var(--linea2); background: var(--panel-2); color: var(--txt);
    font-size: 0.875rem; font-weight: 500; font-family: inherit;
  }
  .lanz-estado {
    margin-top: 8px; padding: 10px 12px; border-radius: 11px;
    background: var(--m-elevado, var(--panel-2)); border: 1px solid var(--m-linea, var(--linea)); display: grid; gap: 4px;
  }
  .renombrar-acciones { display: flex; gap: 8px; }
  .btn-ren-ok {
    min-height: 38px; padding: 0 14px; border-radius: 10px;
    background: var(--pri); color: var(--sobre-pri); font-weight: 600; font-size: 0.8125rem;
  }
  .btn-ren-ok:disabled { opacity: 0.5; cursor: not-allowed; }
  .btn-ren-cancel {
    min-height: 38px; padding: 0 14px; border-radius: 10px;
    background: var(--panel-2); color: var(--txt2); font-weight: 600; font-size: 0.8125rem;
  }
  .renombrar-err { margin: 0; color: var(--atn); font-size: 0.78125rem; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
