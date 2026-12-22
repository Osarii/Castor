import type { Snapshot, Annotation, Capture, Operation } from "./service";
type Send = <T>(project: string, action: string, data?: Record<string, unknown>) => Promise<T>;
export interface OpenedPreview {
  page?: Snapshot | null;
  server_running?: boolean;
  agent?: Record<string, unknown>;
  landing_path?: string | null;
  static_url?: string | null;
  dev_command?: string | null;
  dev_backend?: string | null;
  /** La página se muestra en el navegador de Quimera, no como imágenes. */
  native?: boolean;
}

export function createPreviewOwner(send: Send) {
  let current: { project: string; id: string; opening: Promise<OpenedPreview> } | undefined;
  let disposed = false;
  function release() {
    const old = current;
    current = undefined;
    if (old) {
      const close = () => send(old.project, "close", { preview_id: old.id });
      void old.opening.then(close, close).catch(() => {});
    }
  }
  return {
    release,
    dispose() { disposed = true; release(); },
    async open(project: string, repo: string, engine: string) {
      if (disposed) return null;
      release();
      const id = crypto.randomUUID();
      const owner = { project, id, opening: send<OpenedPreview>(project, "open", { repo, engine, preview_id: id }) };
      current = owner;
      try {
        const restored = await owner.opening;
        if (current !== owner) return null;
        const annotations = await send<Annotation[]>(project, "annotations");
        const captures = await send<Capture[]>(project, "captures");
        const operations = await send<Operation[]>(project, "operations");
        const files = await send<{ path: string; bytes: number }[]>(project, "files");
        return current === owner ? { restored, annotations, captures, operations, files } : null;
      } catch (error) {
        if (current === owner) release();
        throw error;
      }
    },
  };
}
