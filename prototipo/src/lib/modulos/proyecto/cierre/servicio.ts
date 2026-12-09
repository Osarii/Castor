import { invoke } from '@tauri-apps/api/core';
import type { CierreProyecto } from './recorridoModelo';

export const leerCierre = (id: string) => invoke<CierreProyecto | null>('proyecto_cierre', { id, accion: 'estado' });
export const leerCaptura = (id: string, paso: number) => invoke<string>('proyecto_cierre', { id, paso, accion: 'captura' });
export const prepararWebCierre = (id: string, paso?: number) =>
  invoke<string>('proyecto_cierre', { id, paso, accion: 'preparar_web' });
export const accionCierre = (id: string, accion: 'rehacer' | 'guardar' | 'abrir_web', paso?: number) =>
  invoke<void>('proyecto_cierre', { id, paso, accion });
