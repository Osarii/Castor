// Cliente HTTP local para la API de Fiber (loopback únicamente).
// Maneja cookie orch_cid, cabecera CSRF x-orchestor-csrf, Origin y lectura de SSE/evidencia.
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { validarUrlLoopback } from './config';

export type RespuestaBootstrap = {
  csrf: string;
  paired: boolean;
  operator_auth?: string;
};

export type ProyectoLiveFiber = {
  id: string;
  label?: string;
  status?: string;
  repo_root: string;
  head: string;
};

export type RunIniciadoFiber = {
  run_id: string;
  status: string;
  project_id: string;
};

export type EventoFiber = {
  type?: string;
  status?: string;
  message?: string;
  phase?: string;
  agent?: string;
  error?: string;
  result?: Record<string, unknown>;
  [clave: string]: unknown;
};

export interface IClienteFiber {
  bootstrap(): Promise<RespuestaBootstrap>;
  abrirSesion(): Promise<string>;
  crearProyecto(nombre: string): Promise<ProyectoLiveFiber>;
  iniciarMision(sessionId: string, projectId: string, objetivo: string): Promise<RunIniciadoFiber>;
  escucharEventos(runId: string, alEvento: (ev: EventoFiber) => void | Promise<void>): Promise<EventoFiber | null>;
  leerEvidencia(runId: string): Record<string, unknown> | null;
}

function extraerCookieOrch(setCookie: string | null): string | null {
  if (!setCookie) return null;
  const m = /orch_cid=([A-Za-z0-9_-]+)/.exec(setCookie);
  return m ? `orch_cid=${m[1]}` : null;
}

export class ClienteFiber implements IClienteFiber {
  private readonly baseUrl: string;
  private readonly fiberDir: string;
  private readonly fetchImpl: typeof fetch;
  private cookie: string | null = null;
  private csrf: string | null = null;

  constructor(baseUrl: string, fiberDir: string, fetchImpl: typeof fetch = fetch) {
    this.baseUrl = validarUrlLoopback(baseUrl);
    this.fiberDir = fiberDir;
    this.fetchImpl = fetchImpl;
  }

  private cabecerasBase(): Record<string, string> {
    const h: Record<string, string> = { Origin: this.baseUrl };
    if (this.cookie) h.Cookie = this.cookie;
    return h;
  }

  private cabecerasMutacion(): Record<string, string> {
    if (!this.csrf || !this.cookie) {
      throw new Error('Debes llamar a bootstrap() antes de enviar mutaciones a Fiber.');
    }
    return {
      Origin: this.baseUrl,
      Cookie: this.cookie,
      'x-orchestor-csrf': this.csrf,
      'Content-Type': 'application/json',
    };
  }

  async bootstrap(): Promise<RespuestaBootstrap> {
    const res = await this.fetchImpl(`${this.baseUrl}/api/bootstrap`, {
      method: 'GET',
      headers: this.cabecerasBase(),
    });
    if (!res.ok) {
      throw new Error(`Fiber /api/bootstrap respondió ${res.status}.`);
    }
    const nuevaCookie = extraerCookieOrch(res.headers.get('set-cookie'));
    if (nuevaCookie) this.cookie = nuevaCookie;
    const data = (await res.json()) as RespuestaBootstrap;
    if (!data.csrf) throw new Error('Fiber no devolvió token CSRF en /api/bootstrap.');
    this.csrf = data.csrf;
    return data;
  }

  async abrirSesion(): Promise<string> {
    const res = await this.fetchImpl(`${this.baseUrl}/api/sessions/open`, {
      method: 'POST',
      headers: this.cabecerasMutacion(),
      body: JSON.stringify({}),
    });
    if (!res.ok) {
      throw new Error(`Fiber /api/sessions/open respondió ${res.status}.`);
    }
    const data = (await res.json()) as { session?: { id?: string }; id?: string };
    const id = data.session?.id ?? data.id;
    if (!id) throw new Error('Fiber no devolvió id de sesión.');
    return id;
  }

  async crearProyecto(nombre: string): Promise<ProyectoLiveFiber> {
    const limpio = nombre.trim().slice(0, 64) || 'quimera-trabajo';
    const res = await this.fetchImpl(`${this.baseUrl}/api/live-projects`, {
      method: 'POST',
      headers: this.cabecerasMutacion(),
      body: JSON.stringify({ name: limpio }),
    });
    if (!res.ok) {
      throw new Error(`Fiber /api/live-projects respondió ${res.status}.`);
    }
    const data = (await res.json()) as { project?: ProyectoLiveFiber };
    if (!data.project?.id) throw new Error('Fiber no devolvió el proyecto desechable.');
    return data.project;
  }

  async iniciarMision(
    sessionId: string,
    projectId: string,
    objetivo: string
  ): Promise<RunIniciadoFiber> {
    const res = await this.fetchImpl(`${this.baseUrl}/api/sessions/${encodeURIComponent(sessionId)}/runs`, {
      method: 'POST',
      headers: this.cabecerasMutacion(),
      body: JSON.stringify({
        text: objetivo,
        project_id: projectId,
        mode: 'mission',
      }),
    });
    if (!res.ok) {
      const detalle = await res.text().catch(() => '');
      throw new Error(`Fiber rechazó el inicio de misión (${res.status})${detalle ? `: ${detalle.slice(0, 200)}` : ''}`);
    }
    return (await res.json()) as RunIniciadoFiber;
  }

  async escucharEventos(
    runId: string,
    alEvento: (ev: EventoFiber) => void | Promise<void>
  ): Promise<EventoFiber | null> {
    let recibidos = 0;
    let ultimo: EventoFiber | null = null;
    // La API entrega snapshots SSE cerrados; su cierre no significa fin de misión.
    while (true) {
      const res = await this.fetchImpl(`${this.baseUrl}/api/runs/${encodeURIComponent(runId)}/events`, {
        method: 'GET',
        headers: this.cabecerasBase(),
      });
      if (!res.ok || !res.body) {
        throw new Error(`No se pudo abrir el flujo SSE de Fiber (${res.status}).`);
      }

      const reader = res.body.getReader();
      const decoder = new TextDecoder();
      let buffer = '';
      let indice = 0;
      try {
        while (true) {
          const { done, value } = await reader.read();
          if (done) break;
          buffer += decoder.decode(value, { stream: true });
          const bloques = buffer.split('\n\n');
          buffer = bloques.pop() ?? '';
          for (const bloque of bloques) {
            for (const linea of bloque.split('\n')) {
              if (!linea.startsWith('data:')) continue;
              const payload = linea.slice(5).trim();
              if (!payload) continue;
              let ev: EventoFiber;
              try {
                ev = JSON.parse(payload) as EventoFiber;
              } catch {
                continue;
              }
              if (indice++ < recibidos) continue;
              ultimo = ev;
              await alEvento(ev);
            }
          }
        }
      } finally {
        await reader.cancel();
        reader.releaseLock();
      }
      recibidos = indice;
      if (ultimo?.status && ['VERIFIED', 'FAILED', 'CANCELLED'].includes(ultimo.status)) {
        return ultimo;
      }
      await Bun.sleep(1000);
    }
  }

  leerEvidencia(runId: string): Record<string, unknown> | null {
    if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(runId)) return null;
    const rutas = [
      resolve(this.fiberDir, 'evidence', `${runId}.json`),
      resolve(this.fiberDir, 'orchestor', '.data', 'evidence', `${runId}.json`),
    ];
    for (const ruta of rutas) {
      if (existsSync(ruta)) {
        try {
          if (dirname(realpathSync(ruta)) !== realpathSync(dirname(ruta))) return null;
          return JSON.parse(readFileSync(ruta, 'utf8')) as Record<string, unknown>;
        } catch {
          return null;
        }
      }
    }
    return null;
  }
}
