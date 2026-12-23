import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { validar, type Automatizacion, type Cambio, type Corrida, type EntradaAutomatizacion } from './modelo';

export function crearCliente(invocar: typeof invoke = invoke, escuchar: typeof listen = listen) {
  return {
    listar: (proyectoId: string | null = null) => invocar<Automatizacion[]>('automatizaciones_listar', { proyectoId }),
    async guardar(automatizacion: EntradaAutomatizacion) {
      const error = validar(automatizacion);
      if (error) throw new Error(error);
      return invocar<Automatizacion>('automatizaciones_guardar', {
        automatizacion: { ...automatizacion, nombre: automatizacion.nombre.trim() },
      });
    },
    borrar: (id: string) => invocar<void>('automatizaciones_borrar', { id }),
    pausar: (id: string, pausada: boolean) => invocar<Automatizacion>('automatizaciones_pausar', { id, pausada }),
    ejecutar: (id: string) => invocar<Corrida>('automatizaciones_ejecutar', { id }),
    corridas: (id: string) => invocar<Corrida[]>('automatizaciones_corridas', { id }),
    probarPaso: (automatizacion: EntradaAutomatizacion, pasoId: string, entrada: string) => invocar<Corrida>('automatizaciones_probar_paso', { automatizacion, pasoId, entrada }),
    aprobar: (id: string, huella: string) => invocar<void>("automatizaciones_aprobar", { id, huella }),
    rechazar: (id: string) => invocar<void>("automatizaciones_rechazar", { id }),
    cancelar: (corridaId: string) => invocar<void>('automatizaciones_cancelar', { corridaId }),
    escuchar: (recibir: (cambio: Cambio) => void) =>
      escuchar<Cambio>('automatizaciones:cambio', ({ payload }) => recibir(payload), { target: 'main' }),
  };
}
