import { invoke } from '@tauri-apps/api/core';
import { enEscritorio } from '$lib/shell/escritorio.svelte';
import { elegirProveedor, proveedoresValidos, type Proveedor } from '../modelo';

export const CLAVE_PROVEEDOR_CONVERSAR = 'quimera-asistente-proveedor-v1';

/** Estado compartido del proveedor elegido en Conversar para reutilizarlo en Hoy sin duplicar lógica. */
export function crearEstadoProveedorConversar() {
  let proveedores = $state<Proveedor[]>([]);
  let proveedor = $state<Proveedor | ''>('');
  let version = $state('');
  let comprobando = $state(false);
  let error = $state('');
  let avisoFoco = $state(false);
  let consultaActiva = '';

  async function comprobar() {
    if (!enEscritorio || comprobando) return;
    if (document.hidden || !document.hasFocus()) {
      avisoFoco = true;
      return;
    }
    avisoFoco = false;
    const consulta = crypto.randomUUID();
    consultaActiva = consulta;
    comprobando = true;
    error = '';
    try {
      const estado = await invoke<{ proveedores: unknown; version: string }>('asistente_proveedores', { id: consulta });
      if (consultaActiva !== consulta) return;
      const lista = proveedoresValidos(estado.proveedores);
      proveedores = lista;
      version = /^[0-9.]{1,40}$/.test(estado.version) ? estado.version : '';
      let guardado: string | null = proveedor;
      try { guardado = localStorage.getItem(CLAVE_PROVEEDOR_CONVERSAR); } catch { /* sin almacenamiento */ }
      proveedor = elegirProveedor(lista, guardado);
    } catch (e) {
      if (consultaActiva === consulta) {
        proveedores = [];
        proveedor = '';
        error = e instanceof Error ? e.message : String(e);
      }
    } finally {
      if (consultaActiva === consulta) {
        comprobando = false;
        consultaActiva = '';
      }
    }
  }

  function elegir(elegido: Proveedor) {
    proveedor = elegido;
    try { localStorage.setItem(CLAVE_PROVEEDOR_CONVERSAR, elegido); } catch { /* solo sesión */ }
  }

  function cancelarComprobacion() {
    if (!consultaActiva) return;
    const anterior = consultaActiva;
    consultaActiva = '';
    comprobando = false;
    void invoke('asistente_cancelar', { id: anterior }).catch(() => {});
  }

  return {
    get proveedores() { return proveedores; },
    get proveedor() { return proveedor; },
    get version() { return version; },
    get comprobando() { return comprobando; },
    get error() { return error; },
    get avisoFoco() { return avisoFoco; },
    comprobar,
    elegir,
    cancelarComprobacion,
  };
}
