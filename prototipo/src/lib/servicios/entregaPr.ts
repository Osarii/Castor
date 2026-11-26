import { invoke } from '@tauri-apps/api/core';

export interface CandidatoPR { tarea: string; mision: string; commit_fase: string | null }
export interface CommitPR { sha: string; asunto: string; autor: string; verificado: boolean }
export interface PlanPR {
  remoto: string; url: string; rama: string; commit: string; rama_base: string; sha_base: string;
  commits: CommitPR[]; archivos: string[]; hooks: string[]; titulo: string; cuerpo: string; huella: string;
}
export interface ConfirmacionPR { confirmado: true; url: string; rama: string; commit: string; huella: string }

export function confirmarPlan(plan: PlanPR): ConfirmacionPR {
  return { confirmado: true, url: plan.url, rama: plan.rama, commit: plan.commit, huella: plan.huella };
}

export function candidatosPR(id: string): Promise<CandidatoPR[]> {
  return invoke('entrega_pr', { accion: 'candidatos', datos: { id } });
}

export function prepararPR(id: string, tarea: string, commit?: string): Promise<PlanPR> {
  return invoke('entrega_pr', { accion: 'preparar', datos: { id, tarea, commit: commit || null } });
}

export function publicarPR(id: string, tarea: string, plan: PlanPR): Promise<{ pr: string; rama: string; commit: string }> {
  return invoke('entrega_pr', { accion: 'publicar', datos: { id, tarea, commit: plan.commit, remoto: plan.remoto, confirmacion: confirmarPlan(plan) } });
}
