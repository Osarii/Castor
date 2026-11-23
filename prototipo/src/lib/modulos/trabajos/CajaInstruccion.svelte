<script lang="ts">
  import { onDestroy } from 'svelte';
  import { cargarTrabajos, enviarInstruccion, estaEnLinea, reintentarConexion } from '$lib/estado';
  import Grabador from '$lib/ui/Grabador.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';

  let { trabajoId }: { trabajoId: string } = $props();
  const enLinea = $derived(estaEnLinea());

  type Reconocedor = {
    lang: string;
    continuous: boolean;
    interimResults: boolean;
    onresult: ((e: { results: ArrayLike<{ 0: { transcript: string }; isFinal: boolean }> }) => void) | null;
    onerror: ((e: { error: string }) => void) | null;
    onend: (() => void) | null;
    start(): void;
    stop(): void;
  };

  let texto = $state('');
  let enviando = $state(false);
  let dictando = $state(false);
  let usoVoz = $state(false);
  let mostrarGrabador = $state(false);
  let avisoVoz = $state<string | null>(null);
  let reconocedor: Reconocedor | null = null;

  function constructorVoz(): (new () => Reconocedor) | null {
    if (typeof window === 'undefined') return null;
    const w = window as unknown as {
      SpeechRecognition?: new () => Reconocedor;
      webkitSpeechRecognition?: new () => Reconocedor;
    };
    return w.SpeechRecognition ?? w.webkitSpeechRecognition ?? null;
  }

  function detenerDictado() {
    if (reconocedor) {
      try { reconocedor.stop(); } catch { /* sin acción */ }
      reconocedor = null;
    }
    dictando = false;
  }

  function alternarDictado() {
    if (!enLinea) return;
    if (dictando) {
      detenerDictado();
      return;
    }
    const Ctor = constructorVoz();
    if (!Ctor) {
      avisoVoz = 'Tu navegador no admite dictado por voz. Puedes escribir tu instrucción aquí o probar el grabador visual.';
      return;
    }
    avisoVoz = null;
    try {
      const rec = new Ctor();
      rec.lang = 'es-ES';
      rec.continuous = false;
      rec.interimResults = true;
      rec.onresult = (e) => {
        let acumulado = '';
        for (let i = 0; i < e.results.length; i++) {
          acumulado += e.results[i][0].transcript;
        }
        texto = acumulado.trim();
        usoVoz = true;
      };
      rec.onerror = () => {
        avisoVoz = 'No se pudo escuchar el micrófono. Puedes escribir tu instrucción sin problema.';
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
      avisoVoz = 'No se pudo iniciar el dictado por voz. Puedes escribir tu instrucción aquí.';
      dictando = false;
    }
  }

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!enLinea || !texto.trim() || enviando) return;
    detenerDictado();
    enviando = true;
    const ok = await enviarInstruccion(trabajoId, texto, usoVoz ? 'voz' : 'texto');
    enviando = false;
    if (ok) {
      texto = '';
      usoVoz = false;
      avisoVoz = null;
      mostrarGrabador = false;
    }
  }

  onDestroy(() => detenerDictado());
</script>

<div class="caja-wrap">
  {#if !enLinea}
    <div class="solo-lectura" role="status">
      <span>Sin conexión · solo lectura.</span>
      <button type="button" class="btn-reco" onclick={() => void reintentarConexion(cargarTrabajos)}>Reintentar</button>
    </div>
  {:else}
    {#if dictando}
      <div class="escuchando" role="status" aria-live="polite">
        <span class="mono">Escuchando en tu navegador… tu audio no se comparte</span>
        <Ondas n={48} semilla={11} pista="fde" alto={24} />
      </div>
    {/if}

    <form class="caja" onsubmit={enviar}>
      <button
        type="button"
        class="btn-mic"
        class:activo={dictando}
        aria-pressed={dictando}
        aria-label={dictando ? 'Detener dictado por voz' : 'Dictar instrucción por voz'}
        onclick={alternarDictado}
      >
        <Icono nombre={dictando ? 'micOff' : 'mic'} />
      </button>

      <label for="instruccion-input" class="sr-only">Escribe o dicta una instrucción</label>
      <input
        id="instruccion-input"
        type="text"
        placeholder="Escribe o dicta una instrucción…"
        bind:value={texto}
      />

      <button
        type="submit"
        class="btn-enviar"
        aria-label="Enviar instrucción"
        disabled={enviando || !texto.trim()}
      >
        <Icono nombre="enviar" />
      </button>
    </form>

    {#if avisoVoz}
      <div class="aviso-voz" role="status">
        <p>{avisoVoz}</p>
        <button type="button" class="trab-link link-grab" onclick={() => (mostrarGrabador = !mostrarGrabador)}>
          {mostrarGrabador ? 'Ocultar prueba de audio local' : 'Probar grabador visual local'}
        </button>
      </div>
    {/if}

    {#if mostrarGrabador}
      <div class="grab-box">
        <Grabador
          onterminar={(seg) => {
            texto = texto || `Nota de voz local (${seg} s): revisar este punto en el escritorio.`;
            usoVoz = true;
            mostrarGrabador = false;
          }}
        />
      </div>
    {/if}
  {/if}
</div>

<style>
  .caja-wrap {
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
    display: grid;
    gap: 10px;
  }
  .solo-lectura {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding: 12px 14px;
    border-radius: 13px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
    font-weight: 500;
  }
  .btn-reco {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 10px;
    background: var(--bloque);
    color: var(--tx);
    font-weight: 600;
  }
  .escuchando {
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--sel);
    color: var(--pri);
    display: grid;
    gap: 6px;
  }
  .caja {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .caja input {
    flex: 1;
    min-width: 0;
    min-height: 44px;
    padding: 0 14px;
    border-radius: 12px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
  }
  .btn-mic, .btn-enviar {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
  }
  .btn-mic {
    background: var(--bloque-2);
    border: 1px solid var(--line-2);
    color: var(--tx-2);
  }
  .btn-mic.activo {
    background: var(--t-peligro);
    border-color: transparent;
    color: #fff;
  }
  .btn-enviar {
    background: var(--pri);
    color: var(--sobre-pri);
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-enviar:disabled { opacity: 0.45; cursor: not-allowed; }
  .aviso-voz {
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 12.5px;
    display: grid;
    gap: 4px;
  }
  .aviso-voz p { margin: 0; }
  .link-grab { justify-self: start; min-height: 36px; padding: 0; }
  .grab-box {
    padding: 12px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
  }
</style>
