import { invoke } from '@tauri-apps/api/core';

export type EstadoDevtools = {
  github: { disponible: boolean; conectado: boolean };
  postman: { disponible: boolean };
};
export type RepositorioGitHub = { nameWithOwner: string; description?: string; url: string; isPrivate: boolean };
export type PullRequestGitHub = { number: number; title: string; state: string; url: string; updatedAt: string; author: { login: string } };

export const consultarEstadoDevtools = () => invoke<EstadoDevtools>('devtools_estado');
export const listarRepositoriosGitHub = () => invoke<RepositorioGitHub[]>('devtools_github_repos');
export const listarPullRequestsGitHub = (repo: string) => invoke<PullRequestGitHub[]>('devtools_github_prs', { repo });
export const ejecutarColeccionPostman = (repo: string, coleccion: string) =>
  invoke<string>('devtools_postman_ejecutar', { repo, coleccion, confirmado: true });
