import { listen } from '@tauri-apps/api/event';

export function compartirCompletados(escuchar: (recibir: (proyecto: string) => void) => Promise<() => void>) {
  const oyentes = new Set<(proyecto: string) => void>();
  let pendiente: Promise<() => void> | undefined;
  return (recibir: (proyecto: string) => void) => {
    oyentes.add(recibir);
    pendiente ??= escuchar(p => { for (const fn of oyentes) fn(p); }).catch(() => () => {});
    return () => {
      oyentes.delete(recibir);
      if (!oyentes.size) {
        const ultima = pendiente; pendiente = undefined;
        void ultima?.then(detener => detener());
      }
    };
  };
}
export const alCompletarAgente = compartirCompletados(recibir => listen<{ project_id: string }>('agent:completed', e => recibir(e.payload.project_id)));
