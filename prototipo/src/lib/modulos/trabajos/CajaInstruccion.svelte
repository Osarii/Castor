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
      avisoVoz = 'Acá no hay dictado por voz. Podés escribir la instrucción o probar el grabador.';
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
        avisoVoz = 'No se pudo escuchar el micrófono. Podés escribir la instrucción.';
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
      avisoVoz = 'No se pudo iniciar el dictado por voz. Podés escribir la instrucción.';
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

<div class="caja">
  {#if !enLinea}
    <p class="aj-aviso mal" role="status">Sin conexión: solo podés leer. <button type="button" class="aj-b" onclick={() => void reintentarConexion(cargarTrabajos)}>Reintentar</button></p>
  {:else}
    {#if dictando}<div class="escuchando" role="status"><span>Escuchando… tu audio no se comparte.</span><Ondas n={48} semilla={11} pista="fde" alto={24} /></div>{/if}
    <form onsubmit={enviar}>
      <button type="button" class="aj-b" aria-pressed={dictando} aria-label={dictando ? 'Detener dictado por voz' : 'Dictar instrucción por voz'} onclick={alternarDictado}><Icono nombre={dictando ? 'micOff' : 'mic'} /></button>
      <input class="aj-campo" type="text" aria-label="Escribí o dictá una instrucción" placeholder="Escribí o dictá una instrucción…" bind:value={texto} />
      <button type="submit" class="aj-b lleno" disabled={enviando || !texto.trim()}>{enviando ? 'Enviando…' : 'Enviar'}</button>
    </form>
    {#if avisoVoz}<p class="aj-aviso" role="status">{avisoVoz} <button type="button" class="aj-b suelto" onclick={() => (mostrarGrabador = !mostrarGrabador)}>{mostrarGrabador ? 'Ocultar grabador' : 'Probar grabador'}</button></p>{/if}
    {#if mostrarGrabador}<Grabador onterminar={() => (mostrarGrabador = false)} />{/if}
  {/if}
</div>

<style>
  .caja { display:grid; gap:10px; margin-top:6px; }
  form { display:flex; align-items:stretch; gap:8px; }
  input { flex:1; }
  form button :global(.ic) { width:18px; height:18px; }
  .escuchando { display:grid; gap:6px; font-size:14px; color:var(--txt2); }
</style>
