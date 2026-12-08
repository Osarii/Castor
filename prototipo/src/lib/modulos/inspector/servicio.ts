import { invoke } from '@tauri-apps/api/core';
import type { LineaDiff } from '$lib/servicios/vistaCambios';
export type Entrada = { ruta: string; nombre: string; carpeta: boolean; aviso: string | null };
export type Cambio = { ruta: string; estado: string; aviso: string | null };
export const arbol = (repo: string, ruta = '') => invoke<{ entradas: Entrada[]; limitado: boolean }>('inspector_arbol', { repo, ruta });
export const contenido = (repo: string, ruta: string) => invoke<string>('inspector_contenido', { repo, ruta });
export const cambios = (repo: string) => invoke<Cambio[]>('inspector_cambios', { repo });
export const diferencias = (repo: string, ruta: string, indice: boolean) => invoke<LineaDiff[]>('inspector_diff', { repo, ruta, indice });

export const archivosCambiados = (repo: string) => invoke<Cambio[]>('inspector_cambios_archivos', { repo });
