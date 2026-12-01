<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onDestroy } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';
  import {
    actualizarResumenEditable,
    borrarAudioEmpresario,
    empresario,
    enviarProblemaEmpresario,
    fijarEtapaEscucha,
    iniciarResumenContar,
    irAntesDeEnviar,
    mostrarResumenEditable,
    subirArchivoAudioEmpresario,
    volverAContar,
  } from '../estado/empresario.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let { onverTrabajo }: { onverTrabajo: () => void } = $props();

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

  let modo = $state<'escribir' | 'audio'>('escribir');
  let dictando = $state(false);
  let textoDictado = $state('');
  let avisoMic = $state<string | null>(null);
  let reconocedor: Reconocedor | null = null;
  let timer1 = 0;
  let timer2 = 0;
  let timer3 = 0;

  function limpiarTimers() {
    if (timer1) { clearTimeout(timer1); timer1 = 0; }
    if (timer2) { clearTimeout(timer2); timer2 = 0; }
    if (timer3) { clearTimeout(timer3); timer3 = 0; }
  }

  function detenerDictado() {
    if (reconocedor) {
      try { reconocedor.stop(); } catch { /* sin acción */ }
      reconocedor = null;
    }
    dictando = false;
  }

  function alternarDictado() {
    if (dictando) {
      detenerDictado();
      return;
    }
    const w = typeof window !== 'undefined' ? (window as unknown as {
      SpeechRecognition?: new () => Reconocedor;
      webkitSpeechRecognition?: new () => Reconocedor;
    }) : null;
    const Ctor = w?.SpeechRecognition ?? w?.webkitSpeechRecognition;
    if (!Ctor) {
      avisoMic = 'Tu navegador no admite dictado en vivo. Puedes escribir o subir un archivo de audio.';
      return;
    }
    avisoMic = null;
    try {
      const rec = new Ctor();
      rec.lang = 'es-ES';
      rec.continuous = false;
      rec.interimResults = true;
      rec.onresult = (e) => {
        let out = '';
        for (let i = 0; i < e.results.length; i++) out += e.results[i][0].transcript;
        textoDictado = out.trim();
      };
      rec.onerror = () => {
        avisoMic = 'No se pudo escuchar el micrófono. Puedes escribir o subir un audio.';
        dictando = false;
      };
      rec.onend = () => {
        dictando = false;
        reconocedor = null;
      };
      reconocedor = rec;
      dictando = true;
      rec.start();
    } catch {
      avisoMic = 'No se pudo iniciar el dictado. Puedes escribir tus respuestas.';
      dictando = false;
    }
  }

  async function subirArchivo(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file || !sesion.perfil?.id) return;
    await subirArchivoAudioEmpresario(sesion.perfil.id, file, file.name);
  }

  function armarResumen() {
    detenerDictado();
    limpiarTimers();
    const ok = iniciarResumenContar(modo === 'audio' ? textoDictado : undefined);
    if (!ok) return;
    timer1 = window.setTimeout(() => fijarEtapaEscucha('entendiendo'), 650);
    timer2 = window.setTimeout(() => fijarEtapaEscucha('armando'), 1350);
    timer3 = window.setTimeout(() => mostrarResumenEditable(), 2050);
  }

  async function confirmarEnvio() {
    if (!sesion.perfil?.id || empresario.enviando) return;
    await enviarProblemaEmpresario(sesion.perfil.id);
  }

  function partesResaltadas(texto: string, palabras: string[]): { txt: string; marca: boolean }[] {
    if (!palabras.length) return [{ txt: texto, marca: false }];
    const escapadas = palabras.map((p) => p.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    const rx = new RegExp(`(${escapadas.join('|')})`, 'gi');
    return texto.split(rx).filter(Boolean).map((trozo) => ({
      txt: trozo,
      marca: palabras.some((p) => p.toLowerCase() === trozo.toLowerCase()),
    }));
  }

  onDestroy(() => {
    detenerDictado();
    limpiarTimers();
  });
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="contar">
  {#if empresario.pasoContar === 'elegir'}
    <section class="movil-card">
      <span class="mono">Paso 1 de 3 · Cuéntanos</span>
      <h1 class="movil-h1">¿Qué necesitas resolver?</h1>
      <p class="movil-sub">Guíate por estas 3 preguntas sencillas:</p>

      <ol class="guia-3">
        <li>¿Qué te quita más tiempo hoy?</li>
        <li>¿Cómo lo haces actualmente?</li>
        <li>¿Qué quisieras que pasara?</li>
      </ol>

      <div class="modos" role="group" aria-label="Forma de contar tu problema">
        <button
          type="button"
          aria-pressed={modo === 'escribir'}
          class="modo-btn"
          onclick={() => (modo = 'escribir')}
        >
          Escribir
        </button>
        <button
          type="button"
          aria-pressed={modo === 'audio'}
          class="modo-btn"
          onclick={() => (modo = 'audio')}
        >
          <Icono nombre="mic" />Dictar o subir audio
        </button>
      </div>

      {#if modo === 'escribir'}
        <div class="campos">
          <label class="campo">
            <span>1. ¿Qué te quita más tiempo?</span>
            <textarea
              rows="2"
              placeholder="Ej. Cuadrar las ventas del día con el inventario"
              bind:value={empresario.respuestas.quitaTiempo}
            ></textarea>
          </label>
          <label class="campo">
            <span>2. ¿Cómo lo haces hoy?</span>
            <textarea
              rows="2"
              placeholder="Ej. Anotamos en cuaderno y lo pasamos los viernes"
              bind:value={empresario.respuestas.comoHoy}
            ></textarea>
          </label>
          <label class="campo">
            <span>3. ¿Qué quisieras que pasara?</span>
            <textarea
              rows="2"
              placeholder="Ej. Que se descuente solo al cobrar y avise si falta algo"
              bind:value={empresario.respuestas.queQuisieras}
            ></textarea>
          </label>
        </div>
      {:else}
        <div class="audio-box">
          <button
            type="button"
            class="btn-voz"
            class:on={dictando}
            aria-pressed={dictando}
            onclick={alternarDictado}
          >
            <Icono nombre={dictando ? 'micOff' : 'mic'} />
            <span>{dictando ? 'Detener dictado' : 'Empezar a dictar'}</span>
          </button>

          {#if dictando}
            <div class="ondas-vivas">
              <Ondas n={48} semilla={13} pista="fde" alto={28} />
            </div>
          {/if}

          {#if avisoMic}
            <p class="nota-mic" role="status">{avisoMic}</p>
          {/if}

          <label class="campo">
            <span>Texto dictado (puedes editarlo)</span>
            <textarea
              rows="3"
              placeholder="Aquí aparecerá lo que dictes, o puedes escribir una nota…"
              bind:value={textoDictado}
            ></textarea>
          </label>

          <label class="subir-audio">
            <Icono nombre="adjunto" />
            <span>
              {#if empresario.subiendoAudio}
                Subiendo audio privado…
              {:else if empresario.audioSubido}
                Audio guardado: {empresario.audioSubido.nombre}
              {:else}
                Subir un archivo de audio (guardado solo en tu carpeta privada)
              {/if}
            </span>
            <input type="file" accept="audio/*" class="sr-only" onchange={subirArchivo} />
          </label>
        </div>
      {/if}

      <button type="button" class="movil-cta btn-seguir" onclick={armarResumen}>
        Armar mi resumen
      </button>
    </section>

  {:else if empresario.pasoContar === 'escuchando'}
    <section class="movil-card escuchando" aria-live="polite">
      <span class="mono">Preparando tu resumen</span>
      <h1 class="movil-h1">
        {#if empresario.etapaEscucha === 'escuchando'}
          Escuchando…
        {:else if empresario.etapaEscucha === 'entendiendo'}
          Entendiendo tu negocio…
        {:else}
          Armando el resumen…
        {/if}
      </h1>

      <div class="ondas-etapa">
        <Ondas n={56} semilla={21} pista="fde" alto={42} />
      </div>

      <ol class="etapas-escucha">
        <li class:activa={empresario.etapaEscucha === 'escuchando'} class:hecha={empresario.etapaEscucha !== 'escuchando'}>
          1 · Escuchando
        </li>
        <li class:activa={empresario.etapaEscucha === 'entendiendo'} class:hecha={empresario.etapaEscucha === 'armando'}>
          2 · Entendiendo
        </li>
        <li class:activa={empresario.etapaEscucha === 'armando'}>
          3 · Armando el resumen
        </li>
      </ol>

      <button
        type="button"
        class="movil-sec"
        onclick={() => { limpiarTimers(); mostrarResumenEditable(); }}
      >
        Ver resumen ahora
      </button>
    </section>

  {:else if empresario.pasoContar === 'resumen'}
    <section class="movil-card">
      <span class="mono">Paso 2 de 3 · Revisa con calma</span>
      <h1 class="movil-h1">Esto entendimos con tus palabras</h1>
      <p class="movil-sub">Resaltamos los puntos clave. Puedes corregir cualquier palabra antes de enviar.</p>

      <p class="resumen-resaltado">
        {#each partesResaltadas(empresario.resumenEditable, empresario.palabrasResaltadas) as parte, i (i)}
          {#if parte.marca}
            <mark>{parte.txt}</mark>
          {:else}
            {parte.txt}
          {/if}
        {/each}
      </p>

      <label class="campo" style="margin-top:12px">
        <span>Corregir texto (opcional)</span>
        <textarea
          rows="4"
          value={empresario.resumenEditable}
          oninput={(e) => actualizarResumenEditable((e.currentTarget as HTMLTextAreaElement).value)}
        ></textarea>
      </label>

      <div class="acc-col">
        <button type="button" class="movil-cta" onclick={irAntesDeEnviar}>
          Continuar
        </button>
        <button type="button" class="movil-link" onclick={volverAContar}>
          Volver a editar preguntas
        </button>
      </div>
    </section>

  {:else if empresario.pasoContar === 'antes_enviar'}
    <section class="movil-card">
      <span class="mono">Paso 3 de 3 · Antes de enviar</span>
      <h1 class="movil-h1">Lo que verá tu consultor</h1>

      <div class="movil-priv" style="margin: 10px 0 12px">
        <Icono nombre="candado" />
        <span>Sin analíticas. Tu audio no se comparte. Solo se envía este resumen cuando tú confirmes.</span>
      </div>

      <div class="vista-previa">
        <span class="mono">Resumen para el consultor</span>
        <p>{empresario.resumenEditable}</p>
        <div class="estado-audio">
          {#if empresario.audioSubido}
            <span>Audio privado guardado: <strong>{empresario.audioSubido.nombre}</strong></span>
          {:else if empresario.audioBorrado}
            <span>Tu audio fue borrado definitivamente. Solo queda el texto.</span>
          {:else}
            <span>Sin audio adjunto (solo texto).</span>
          {/if}
        </div>
      </div>

      <div class="acc-col">
        <button
          type="button"
          class="btn-borrar-audio"
          disabled={!empresario.audioSubido}
          onclick={() => void borrarAudioEmpresario()}
        >
          {empresario.audioBorrado ? 'Audio borrado' : 'Borrar mi audio'}
        </button>

        <button
          type="button"
          class="movil-cta"
          disabled={empresario.enviando}
          onclick={() => void confirmarEnvio()}
        >
          {empresario.enviando ? 'Enviando…' : 'Enviar al consultor'}
        </button>

        <button type="button" class="movil-link" onclick={mostrarResumenEditable}>
          Volver al resumen
        </button>
      </div>
    </section>

  {:else}
    <section class="movil-card enviado">
      <span class="ic-ok"><Icono nombre="hecho" /></span>
      <h1 class="movil-h1">¡Listo, ya lo recibimos!</h1>
      <p class="movil-sub">
        Tu problema quedó guardado y un consultor podrá revisarlo para enviarte una propuesta clara.
      </p>
      <div class="acc-col">
        <button type="button" class="movil-cta" onclick={onverTrabajo}>
          Ir a Mi trabajo
        </button>
        <button type="button" class="movil-link" onclick={volverAContar}>
          Contar otro problema
        </button>
      </div>
    </section>
  {/if}
</div>

<style>
  .contar { display: grid; gap: 12px; }
  .guia-3 {
    margin: 10px 0 14px;
    padding: 12px 14px 12px 30px;
    border-radius: 14px;
    background: var(--panel-2);
    color: var(--txt2);
    font-size: 0.84375rem;
    display: grid;
    gap: 4px;
  }
  .modos { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 14px; }
  .modo-btn {
    min-height: 44px;
    padding: 0 10px;
    border-radius: 12px;
    background: var(--panel-2);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font-size: 0.8125rem;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
  }
  .modo-btn[aria-pressed='true'] {
    background: var(--prif);
    color: var(--pri-t);
    border-color: var(--pri-t);
  }
  :global([data-theme='dark']) .modo-btn[aria-pressed='true'] { color: var(--pri-t); }

  .campos, .audio-box { display: grid; gap: 10px; }
  .campo { display: grid; gap: 5px; font-size: 0.8125rem; font-weight: 600; }
  .campo textarea {
    width: 100%;
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--linea2);
    background: var(--panel-2);
    color: var(--txt);
    font: inherit;
    font-weight: 400;
    resize: vertical;
  }
  .btn-voz {
    min-height: 52px;
    border-radius: 14px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 700;
    font-size: 0.90625rem;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .btn-voz.on { background: var(--rojo); color: var(--sobre-error); }
  .ondas-vivas { padding: 10px 12px; border-radius: 12px; background: var(--prif); }
  .nota-mic {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--atnf);
    color: var(--atn);
    font-size: 0.78125rem;
  }
  .subir-audio {
    min-height: 46px;
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px dashed var(--linea2);
    background: var(--panel-2);
    color: var(--txt2);
    font-size: 0.8125rem;
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  .btn-seguir { margin-top: 14px; }

  .escuchando { display: grid; gap: 14px; text-align: center; }
  .ondas-etapa { padding: 18px 14px; border-radius: 16px; background: var(--panel-2); }
  .etapas-escucha { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; text-align: left; }
  .etapas-escucha li {
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--panel-2);
    color: var(--txt3);
    font-size: 0.84375rem;
    font-weight: 500;
  }
  .etapas-escucha li.activa {
    background: var(--prif);
    color: var(--pri-t);
    font-weight: 700;
  }
  :global([data-theme='dark']) .etapas-escucha li.activa { color: var(--pri-t); }
  .etapas-escucha li.hecha { color: var(--txt); }

  .resumen-resaltado {
    margin: 12px 0 0;
    padding: 14px;
    border-radius: 14px;
    background: var(--panel-2);
    font-size: 0.90625rem;
    line-height: 1.55;
  }
  .resumen-resaltado mark {
    background: var(--prif);
    color: inherit;
    padding: 1px 4px;
    border-radius: 5px;
    font-weight: 600;
  }

  .vista-previa {
    padding: 14px;
    border-radius: 14px;
    background: var(--panel-2);
    border: 1px solid var(--linea);
    display: grid;
    gap: 8px;
  }
  .vista-previa p { margin: 0; font-size: 0.875rem; line-height: 1.5; }
  .estado-audio { padding-top: 8px; border-top: 1px solid var(--linea); font-size: 0.78125rem; color: var(--txt2); }
  .acc-col { display: grid; gap: 8px; margin-top: 14px; }
  .btn-borrar-audio {
    width: 100%;
    min-height: 44px;
    padding: 0 14px;
    border-radius: 12px;
    background: var(--rojof);
    color: var(--rojo);
    border: 1px solid color-mix(in srgb, var(--rojo) 40%, transparent);
    font-weight: 600;
    font-size: 0.84375rem;
  }
  :global([data-theme='dark']) .btn-borrar-audio { color: var(--rojo); border-color: color-mix(in srgb, var(--rojo) 40%, transparent); }
  .btn-borrar-audio:disabled { opacity: 0.45; cursor: not-allowed; }

  .enviado { text-align: center; display: grid; justify-items: center; gap: 8px; }
  .ic-ok {
    width: 54px; height: 54px; border-radius: 50%;
    background: var(--prif); color: var(--pri-t);
    display: grid; place-items: center;
  }
  .ic-ok :global(.ic) { width: 28px; height: 28px; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
