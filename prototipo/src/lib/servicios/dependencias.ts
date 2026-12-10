import { invoke } from '@tauri-apps/api/core';

export interface PlanDependencias {
  commit: string;
  aprobado: boolean;
  personalizado: boolean;
  requiere_revision: boolean;
  comandos: string[];
  limpieza: string[];
  red: boolean;
  plan: {
    pasos: { ecosistema: string; carpeta: string; instalar: string; pruebas: string; ejecuta_codigo_al_instalar: boolean }[];
    ignorar: string[];
    faltantes: string[];
  };
}

export const dependenciasProyecto = {
  plan(repo: string) {
    return invoke<PlanDependencias | null>('dependencias_plan', { repo });
  },
  confirmar(repo: string, commit: string) {
    return invoke<string>('dependencias_confirmar', { repo, commit, confirmado: true });
  },
  nuevaApp(repo: string, permitido: boolean) {
    return invoke<void>('dependencias_nueva_app', { repo, permitido });
  },
};
