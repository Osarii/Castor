// Registro único de pantallas. Para añadir una sección nueva:
//   1. crea su carpeta en src/lib/modulos/<nombre>/ con su componente;
//   2. añade aquí una entrada (y su id en el tipo Pantalla de estado/navegacion).
// La app, la barra DEVSEC y la barra superior se arman a partir de esta lista.
import type { Component } from 'svelte';
import type { Pantalla } from '$lib/estado';
import type { NombreIcono } from '$lib/iconos';
import DesignMode from './design/DesignMode.svelte';
import Lienzo from './lienzo/Lienzo.svelte';
import VistaChat from './chat/VistaChat.svelte';
import Panel from './panel/Panel.svelte';
import Reuniones from './reuniones/Reuniones.svelte';
import Transcripciones from './transcripciones/Transcripciones.svelte';
import Castor from './castor/Castor.svelte';
import Trabajos from './trabajos/Trabajos.svelte';
import Escucha from './escucha/Escucha.svelte';

export type Modulo = {
  id: Pantalla;
  titulo: string;
  componente: Component;
  /** Sigue montada al salir (conserva su estado). Solo para pantallas que lo necesitan. */
  persistente?: boolean;
  /** Si aparece en la barra DEVSEC (el lienzo vive en la barra de Proyectos). */
  enDevsec?: { icono: NombreIcono; extra?: string };
};

export const modulos: Modulo[] = [
  { id: 'design', titulo: 'Design Mode', componente: DesignMode, persistente: true, enDevsec: { icono: 'panel' } },
  { id: 'lienzo', titulo: 'Lienzo', componente: Lienzo, persistente: true },
  { id: 'chat', titulo: 'Chats', componente: VistaChat },
  // El Panel es la entrada de DEVSEC: queda montado (dormido) para que abrir DEVSEC no tenga que construirlo.
  { id: 'panel', titulo: 'Panel', componente: Panel, persistente: true, enDevsec: { icono: 'panel' } },
  { id: 'reuniones', titulo: 'Reuniones', componente: Reuniones, enDevsec: { icono: 'cal', extra: '3 hoy' } },
  { id: 'trabajos', titulo: 'Trabajos', componente: Trabajos, enDevsec: { icono: 'maletin', extra: '3' } },
  { id: 'escucha', titulo: 'Escucha', componente: Escucha, enDevsec: { icono: 'campana' } },
  { id: 'transcripciones', titulo: 'Transcripciones', componente: Transcripciones, enDevsec: { icono: 'onda' } },
  { id: 'castor', titulo: 'Castor', componente: Castor, enDevsec: { icono: 'libro' } },
];

export const tituloDe = (id: Pantalla) => modulos.find((m) => m.id === id)?.titulo ?? '';
