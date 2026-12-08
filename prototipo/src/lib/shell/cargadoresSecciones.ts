import type { Component } from 'svelte';
import { cargadoresPaneles, mensajesPaneles } from '$lib/modulos/registro';
import { esVistaAsistente, pestanaDeAjustes, vistaDestino, type DestinoNavegacion, type VistaNavegacion } from './navegacionModelo';

type CargadorSeccion = () => Promise<{ default: Component<{ visible?: boolean; id?: string }> | Component }>;
type SeccionDiferida = { cargar: CargadorSeccion; mensajes: readonly [string, string]; soloFde?: boolean };

const seccionesAdicionales: Partial<Record<VistaNavegacion, SeccionDiferida>> = {
    'lista-proyectos': {
      cargar: () => import('$lib/modulos/proyecto/Lista.svelte'),
      mensajes: ['Abriendo proyectos…', 'No se pudieron abrir los proyectos.'],
    },
    agentes: {
      cargar: () => import('$lib/modulos/ajustes/RegistroAgentes.svelte'),
      mensajes: ['Abriendo agentes…', 'No se pudieron abrir los agentes.'],
    },
    'bot-quimera': {
      cargar: () => import('$lib/modulos/asistente/BotQuimera.svelte'),
      mensajes: ['Abriendo Bot Quimera…', 'No se pudo abrir Bot Quimera.'],
    },
    'fases-proyecto': {
      cargar: () => import('$lib/modulos/tablero/ResumenTablero.svelte'),
      mensajes: ['Abriendo fases por proyecto…', 'No se pudieron abrir las fases.'],
    },
    navegador: {
      cargar: (() => import('$lib/modulos/internet/Navegador.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo navegador…', 'No se pudo abrir el navegador.'],
    },
    ajustes: {
      cargar: (() => import('./AjustesIntegrados.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo ajustes…', 'No se pudieron abrir los ajustes.'],
    },
    reuniones: {
      cargar: (() => import('$lib/modulos/reuniones/Reuniones.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo reuniones…', 'No se pudieron abrir las reuniones.'],
    },
    reportes: {
      cargar: (() => import('$lib/modulos/escucha/Escucha.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo reportes…', 'No se pudieron abrir los reportes.'],
      soloFde: true,
    },
    concentracion: {
      cargar: (() => import('./Concentracion.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo concentración…', 'No se pudo abrir concentración.'],
    },
    actividad: {
      cargar: (() => import('./Actividad.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo actividad…', 'No se pudo abrir la actividad.'],
    },
    consumo: {
      cargar: (() => import('$lib/modulos/ajustes/PanelConsumo.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo consumo…', 'No se pudo abrir el consumo.'],
    },
    biblioteca: {
      cargar: (() => import('$lib/modulos/quimera/Biblioteca.svelte')) as CargadorSeccion,
      mensajes: ['Abriendo biblioteca…', 'No se pudo abrir la biblioteca.'],
    },
  };

export function cargarSeccion(destino: DestinoNavegacion): SeccionDiferida | undefined {
  let id = vistaDestino(destino);
  if (esVistaAsistente(id)) return seccionesAdicionales['bot-quimera'];
  if (pestanaDeAjustes(id)) return seccionesAdicionales.ajustes;
  if (id === 'preguntas' || id === 'integracion') id = 'cerebro';
  if (Object.hasOwn(cargadoresPaneles, id)) {
    const clave = id as keyof typeof cargadoresPaneles;
    return { cargar: cargadoresPaneles[clave] as CargadorSeccion, mensajes: mensajesPaneles[clave] };
  }
  return seccionesAdicionales[id];
}
