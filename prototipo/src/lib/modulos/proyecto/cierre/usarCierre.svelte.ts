import { enEscritorio } from '$lib/shell/escritorio.svelte';
import { irDiseno } from '$lib/estado/navegacion.svelte';
import { abrirEnNavegadorIntegrado, type CierreProyecto } from './recorridoModelo';
import { accionCierre, leerCierre, prepararWebCierre } from './servicio';

/** Estado y acciones del cierre de una tarea integrada. La Portada muestra el resultado y el resumen por separado. */
export function usarCierre(objetivo: () => string | undefined, proyecto: () => string) {
  let cierre = $state<CierreProyecto | null>(null);
  let errorLectura = $state('');
  let aviso = $state('');
  let ocupado = $state(false);
  let visor = $state(false);
  let revision = $state(0);

  $effect(() => {
    const id = objetivo();
    void revision;
    cierre = null;
    let vigente = true;
    let temporizador: ReturnType<typeof setTimeout> | undefined;
    const leer = async () => {
      let seguir = true;
      try {
        const estado = await leerCierre(id!);
        if (!vigente) return;
        cierre = estado;
        errorLectura = '';
        seguir = estado?.estado !== 'terminado' && estado?.estado !== 'fallido';
      } catch (error) { if (vigente) errorLectura = String(error); }
      if (vigente && seguir) temporizador = setTimeout(leer, 2000);
    };
    if (enEscritorio && id) void leer();
    return () => { vigente = false; clearTimeout(temporizador); };
  });

  async function hacer(tarea: () => Promise<void>) {
    ocupado = true;
    aviso = '';
    try { await tarea(); }
    catch (error) { aviso = String(error); }
    finally { ocupado = false; }
  }

  return {
    get datos() { return cierre; },
    get terminado() { return cierre?.estado === 'terminado'; },
    get errorLectura() { return errorLectura; },
    get aviso() { return aviso; },
    get ocupado() { return ocupado; },
    get visor() { return visor; },
    abrirVisor() { visor = true; },
    cerrarVisor() { visor = false; aviso = ''; },
    actuar: (accion: 'copiar' | 'guardar' | 'rehacer' | 'abrir_web', paso?: number) => hacer(async () => {
      if (accion === 'copiar') {
        await (await import('@tauri-apps/plugin-clipboard-manager')).writeText(cierre?.resumen ?? '');
        aviso = 'Resumen copiado.';
        return;
      }
      await accionCierre(objetivo()!, accion, paso);
      if (accion === 'rehacer') revision++;
      if (accion === 'abrir_web') aviso = 'La vista previa se abrió en el navegador del sistema y estará disponible durante 15 minutos.';
    }),
    abrirIntegrado: (paso?: number) => hacer(async () => { await abrirEnNavegadorIntegrado(objetivo()!, proyecto(), {
      paso,
      preparar: prepararWebCierre,
      abrirDiseno: irDiseno,
      cerrarVisor: () => { visor = false; aviso = ''; },
    }); }),
  };
}
export type ControlCierre = ReturnType<typeof usarCierre>;
