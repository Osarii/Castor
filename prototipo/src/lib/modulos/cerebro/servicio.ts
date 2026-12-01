import { cerebro } from '$lib/servicios/cerebro';
import type { Memoria } from './modelo';
export function cargar(repo: string) { return cerebro<Memoria>('listar', { repo }); }
export function activar(repo: string, activo: boolean) { return cerebro<Memoria>('activar', { repo, activo }); }
export function borrar(repo: string, id: string) { return cerebro<Memoria>('borrar', { repo, id }); }
