// Servicio para la gestión de actualizaciones automáticas de Quimera (Tauri 2).
// Respeta la regla de consentimiento: NO descarga ni instala en silencio.
// Solo consulta disponibilidad al iniciar y espera la confirmación del usuario para descargar.

export interface EventoDescarga {
  event: 'Started' | 'Progress' | 'Finished';
  data?: {
    contentLength?: number;
    chunkLength?: number;
  };
}

export interface ActualizacionTauri {
  version: string;
  currentVersion?: string;
  date?: string;
  body?: string;
  downloadAndInstall: (onProgress?: (event: EventoDescarga) => void) => Promise<void>;
}

export interface ClienteUpdater {
  check: () => Promise<ActualizacionTauri | null>;
  relaunch: () => Promise<void>;
}

export type FaseActualizacion =
  | 'inactivo'
  | 'buscando'
  | 'al_dia'
  /** La publicación no trae versión para este sistema (por ejemplo, Mac Intel): no es un error del usuario. */
  | 'sin_version'
  | 'disponible'
  | 'descargando'
  | 'instalando'
  | 'error';

export interface InfoDisponible {
  version: string;
  versionActual?: string;
  notas?: string;
  fecha?: string;
}

export interface ProgresoDescarga {
  bytesDescargados: number;
  bytesTotales?: number;
  porcentaje: number;
}

export interface EstadoActualizacion {
  fase: FaseActualizacion;
  disponible?: InfoDisponible;
  progreso?: ProgresoDescarga;
  error?: string;
}

export type OyenteEstado = (estado: EstadoActualizacion) => void;

/**
 * Crea un cliente por defecto utilizando los plugins oficiales de Tauri v2.
 * Si no está disponible el entorno de Tauri (por ejemplo, en un navegador web o prueba sin mock),
 * lanza un error descriptivo.
 */
export async function crearClienteTauriPorDefecto(): Promise<ClienteUpdater> {
  const { check } = await import('@tauri-apps/plugin-updater');
  const { relaunch } = await import('@tauri-apps/plugin-process');

  return {
    check: async () => {
      const actualizacion = await check();
      if (!actualizacion) return null;

      return {
        version: actualizacion.version,
        currentVersion: actualizacion.currentVersion,
        date: actualizacion.date,
        body: actualizacion.body,
        downloadAndInstall: async (onProgress) => {
          await actualizacion.downloadAndInstall((event) => {
            if (onProgress) {
              onProgress(event as EventoDescarga);
            }
          });
        },
      };
    },
    relaunch: async () => {
      await relaunch();
    },
  };
}

export class ServicioActualizacion {
  private estado: EstadoActualizacion = { fase: 'inactivo' };
  private oyentes: Set<OyenteEstado> = new Set();
  private cliente?: ClienteUpdater;
  private actualizacionPendiente: ActualizacionTauri | null = null;

  constructor(cliente?: ClienteUpdater) {
    this.cliente = cliente;
  }

  private async obtenerCliente(): Promise<ClienteUpdater> {
    if (!this.cliente) {
      this.cliente = await crearClienteTauriPorDefecto();
    }
    return this.cliente;
  }

  public obtenerEstado(): EstadoActualizacion {
    return { ...this.estado };
  }

  public suscribir(oyente: OyenteEstado): () => void {
    this.oyentes.add(oyente);
    oyente(this.obtenerEstado());
    return () => {
      this.oyentes.delete(oyente);
    };
  }

  private emitir(nuevoEstado: EstadoActualizacion): void {
    this.estado = nuevoEstado;
    for (const oyente of this.oyentes) {
      try {
        oyente(this.obtenerEstado());
      } catch (err) {
        console.error('Error en oyente de actualización:', err);
      }
    }
  }

  /**
   * Consulta si existe una versión más reciente sin descargar nada.
   */
  public async buscarActualizacion(): Promise<EstadoActualizacion> {
    this.emitir({ fase: 'buscando' });
    try {
      const cliente = await this.obtenerCliente();
      const actualizacion = await cliente.check();

      if (actualizacion) {
        this.actualizacionPendiente = actualizacion;
        const disponible: InfoDisponible = {
          version: actualizacion.version,
          versionActual: actualizacion.currentVersion,
          notas: actualizacion.body,
          fecha: actualizacion.date,
        };
        const nuevo: EstadoActualizacion = {
          fase: 'disponible',
          disponible,
        };
        this.emitir(nuevo);
        return nuevo;
      }

      this.actualizacionPendiente = null;
      const alDia: EstadoActualizacion = { fase: 'al_dia' };
      this.emitir(alDia);
      return alDia;
    } catch (err) {
      const mensaje = err instanceof Error ? err.message : String(err);
      if (/platform|plataforma/i.test(mensaje)) {
        this.actualizacionPendiente = null;
        const sinVersion: EstadoActualizacion = { fase: 'sin_version', error: mensaje };
        this.emitir(sinVersion);
        return sinVersion;
      }
      const conError: EstadoActualizacion = {
        fase: 'error',
        error: mensaje,
      };
      this.emitir(conError);
      return conError;
    }
  }

  /**
   * Inicia la descarga e instalación. Solo debe ejecutarse tras el consentimiento del usuario.
   */
  public async descargarEInstalar(): Promise<void> {
    if (!this.actualizacionPendiente) {
      // Si no tenemos la referencia en memoria, intentamos buscarla de nuevo
      const res = await this.buscarActualizacion();
      if (res.fase !== 'disponible' || !this.actualizacionPendiente) {
        throw new Error('No hay ninguna actualización disponible para descargar.');
      }
    }

    const actualizacion = this.actualizacionPendiente;
    let bytesDescargados = 0;
    let bytesTotales: number | undefined;

    this.emitir({
      fase: 'descargando',
      disponible: {
        version: actualizacion.version,
        versionActual: actualizacion.currentVersion,
        notas: actualizacion.body,
        fecha: actualizacion.date,
      },
      progreso: {
        bytesDescargados: 0,
        bytesTotales: undefined,
        porcentaje: 0,
      },
    });

    try {
      await actualizacion.downloadAndInstall((event) => {
        if (event.event === 'Started') {
          bytesTotales = event.data?.contentLength;
          this.emitir({
            fase: 'descargando',
            disponible: {
              version: actualizacion.version,
              versionActual: actualizacion.currentVersion,
              notas: actualizacion.body,
              fecha: actualizacion.date,
            },
            progreso: {
              bytesDescargados,
              bytesTotales,
              porcentaje: 0,
            },
          });
        } else if (event.event === 'Progress') {
          const chunk = event.data?.chunkLength ?? 0;
          bytesDescargados += chunk;
          const porcentaje = bytesTotales && bytesTotales > 0
            ? Math.min(100, Math.round((bytesDescargados / bytesTotales) * 100))
            : 0;

          this.emitir({
            fase: 'descargando',
            disponible: {
              version: actualizacion.version,
              versionActual: actualizacion.currentVersion,
              notas: actualizacion.body,
              fecha: actualizacion.date,
            },
            progreso: {
              bytesDescargados,
              bytesTotales,
              porcentaje,
            },
          });
        } else if (event.event === 'Finished') {
          this.emitir({
            fase: 'instalando',
            disponible: {
              version: actualizacion.version,
              versionActual: actualizacion.currentVersion,
            },
          });
        }
      });

      // La instalación concluyó; reiniciamos la aplicación para aplicar cambios
      const cliente = await this.obtenerCliente();
      await cliente.relaunch();
    } catch (err) {
      const mensaje = err instanceof Error ? err.message : String(err);
      this.emitir({
        fase: 'error',
        error: mensaje,
        disponible: {
          version: actualizacion.version,
        },
      });
      throw err;
    }
  }

  /**
   * Oculta el aviso actual permitiendo continuar usando la app con normalidad.
   */
  public descartarAviso(): void {
    this.emitir({ fase: 'inactivo' });
  }

  /**
   * Reintenta el chequeo o proceso tras un fallo.
   */
  public async reintentar(): Promise<void> {
    if (this.actualizacionPendiente) {
      await this.descargarEInstalar();
    } else {
      await this.buscarActualizacion();
    }
  }
}

/**
 * Instancia singleton global para el ciclo de vida de la aplicación.
 */
export const servicioActualizacion = new ServicioActualizacion();
