import { describe, expect, test, mock } from 'bun:test';
import { construirOpcionesMenu, calcularPosicionMenu, type ContextoBlanco } from './menu';
import type { Proyecto, Propuesta } from '$lib/tipos';

const proyFerreteria: Proyecto = {
  id: 'ferreteria',
  nombre: 'Ferretería Prueba',
  iniciales: 'FP',
  color: '#7cb342',
  estado: 'curso',
  estadoTexto: 'En curso',
  subtitulo: 'En curso',
  x: 0,
  y: 0,
  resumen: { texto: '', pasos: 2, filas: [] },
  etapas: [
    { id: 'entrevista', tipo: 'ENTREVISTA', estado: 'ok', titulo: 'Entrevista', resumen: { texto: '', filas: [] } },
    { id: 'requisitos', tipo: 'REQUISITOS', estado: 'ok', titulo: 'Requisitos', resumen: { texto: '', filas: [] } },
  ],
  dispositivo: 'Mac',
  tareas: [],
};

const proyClinica: Proyecto = {
  id: 'clinica',
  nombre: 'Clínica Prueba',
  iniciales: 'CP',
  color: '#4f7fa6',
  estado: 'curso',
  estadoTexto: 'En curso',
  subtitulo: 'En curso',
  x: 0,
  y: 0,
  resumen: { texto: '', pasos: 1, filas: [] },
  etapas: [
    { id: 'entrevista', tipo: 'ENTREVISTA', estado: 'ok', titulo: 'Entrevista', resumen: { texto: '', filas: [] } },
  ],
  dispositivo: 'Mac',
  tareas: [],
};

const propuestaFarmacia: Propuesta = {
  transcripcion: 'tx-1',
  cuando: 'hoy',
  datos: [],
  proyecto: {
    ...proyFerreteria,
    id: 'farmacia',
    nombre: 'Farmacia San Rafael',
    iniciales: 'FS',
  },
};

describe('Menú contextual del lienzo', () => {

  describe('Opciones sobre el fondo del lienzo', () => {
    test('con propuesta lista para crear, «Crear proyecto» está habilitado y ejecuta la acción', async () => {
      const mockCrear = mock(() => Promise.resolve());
      const mockAjustar = mock(() => {});
      const mockCentrar = mock(() => {});

      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'fondo' },
        propuesta: {
          datos: propuestaFarmacia as Propuesta,
          fase: 'lista',
        },
        proyectoAbiertoId: null,
        acciones: {
          crearProyecto: mockCrear,
          ajustarVista: mockAjustar,
          centrar: mockCentrar,
        },
      });

      expect(opciones).toHaveLength(3);

      const opCrear = opciones.find((o) => o.id === 'crear-proyecto')!;
      expect(opCrear.etiqueta).toBe('Crear proyecto');
      expect(opCrear.deshabilitado).toBe(false);
      expect(opCrear.nota).toBe('Farmacia San Rafael');

      await opCrear.ejecutar();
      expect(mockCrear).toHaveBeenCalledTimes(1);

      const opAjustar = opciones.find((o) => o.id === 'ajustar-vista')!;
      opAjustar.ejecutar();
      expect(mockAjustar).toHaveBeenCalledTimes(1);

      const opCentrar = opciones.find((o) => o.id === 'centrar')!;
      opCentrar.ejecutar();
      expect(mockCentrar).toHaveBeenCalledTimes(1);
    });

    test('sin propuesta pendiente, «Crear proyecto» sigue activo y abre un trabajo propio', () => {
      const nuevo = mock(() => {});
      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'fondo' },
        propuesta: {
          datos: null,
          fase: 'lista',
        },
        proyectoAbiertoId: null,
        acciones: { nuevoTrabajo: nuevo },
      });

      const opCrear = opciones.find((o) => o.id === 'crear-proyecto')!;
      expect(opCrear.deshabilitado).toBe(false);
      expect(opCrear.nota).toBe('Nuevo trabajo propio');
      opCrear.ejecutar();
      expect(nuevo).toHaveBeenCalledTimes(1);
    });

    test('sin sesión pendiente explica qué falta y ofrece ir a Reuniones; un error de creación se muestra', () => {
      const ir = mock(() => {});
      const sin = construirOpcionesMenu({
        blanco: { tipo: 'fondo' }, propuesta: { datos: null, fase: 'lista' }, proyectoAbiertoId: null, acciones: { irReuniones: ir },
      });
      expect(sin.find((o) => o.id === 'crear-proyecto')!.ayuda).toContain('trabajo propio');
      sin.find((o) => o.id === 'ir-reuniones')!.ejecutar();
      expect(ir).toHaveBeenCalledTimes(1);
      const err = construirOpcionesMenu({
        blanco: { tipo: 'fondo' }, propuesta: { datos: null, fase: 'lista', error: 'Sesión descartada' }, proyectoAbiertoId: null, acciones: {},
      });
      expect(err.find((o) => o.id === 'crear-proyecto')!.ayuda).toContain('Sesión descartada');
    });

    test('en fase creando, muestra «Creando proyecto…» deshabilitado', () => {
      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'fondo' },
        propuesta: {
          datos: propuestaFarmacia as Propuesta,
          fase: 'creando',
        },
        proyectoAbiertoId: null,
        acciones: {},
      });

      const opCrear = opciones.find((o) => o.id === 'crear-proyecto')!;
      expect(opCrear.etiqueta).toBe('Creando proyecto…');
      expect(opCrear.deshabilitado).toBe(true);
      expect(opCrear.nota).toBe('En proceso');
    });
  });

  describe('Opciones sobre un proyecto', () => {
    test('proyecto cerrado con entrevista y requisitos (ferretería)', () => {
      const mockAlternar = mock((id: string) => {});
      const mockEntrevista = mock((p: Proyecto) => {});
      const mockRequisitos = mock((p: Proyecto) => {});

      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'proyecto', proyecto: proyFerreteria },
        propuesta: { datos: null, fase: 'lista' },
        proyectoAbiertoId: null,
        acciones: {
          alternarProyecto: mockAlternar,
          verEntrevista: mockEntrevista,
          verRequisitos: mockRequisitos,
        },
      });

      const opAbrir = opciones.find((o) => o.id === 'abrir-proyecto')!;
      expect(opAbrir.etiqueta).toBe('Abrir');
      opAbrir.ejecutar();
      expect(mockAlternar).toHaveBeenCalledWith('ferreteria');

      const opEntrevista = opciones.find((o) => o.id === 'ver-entrevista')!;
      expect(opEntrevista.deshabilitado).toBe(false);
      opEntrevista.ejecutar();
      expect(mockEntrevista).toHaveBeenCalledWith(proyFerreteria);

      const opReq = opciones.find((o) => o.id === 'ver-requisitos')!;
      expect(opReq.deshabilitado).toBe(false);
      opReq.ejecutar();
      expect(mockRequisitos).toHaveBeenCalledWith(proyFerreteria);
    });

    test('proyecto abierto muestra opción «Cerrar proyecto»', () => {
      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'proyecto', proyecto: proyFerreteria },
        propuesta: { datos: null, fase: 'lista' },
        proyectoAbiertoId: 'ferreteria',
        acciones: {},
      });

      const opAbrir = opciones.find((o) => o.id === 'abrir-proyecto')!;
      expect(opAbrir.etiqueta).toBe('Cerrar proyecto');
    });

    test('proyecto sin requisitos (clínica) muestra «Ver requisitos» deshabilitado', () => {
      const opciones = construirOpcionesMenu({
        blanco: { tipo: 'proyecto', proyecto: proyClinica },
        propuesta: { datos: null, fase: 'lista' },
        proyectoAbiertoId: null,
        acciones: {},
      });

      const opReq = opciones.find((o) => o.id === 'ver-requisitos')!;
      expect(opReq.deshabilitado).toBe(true);
      expect(opReq.nota).toBe('Pendiente');
    });
  });

  describe('Cálculo de posición y contención en pantalla', () => {
    test('en el centro de la pantalla mantiene las coordenadas del clic', () => {
      const pos = calcularPosicionMenu(
        { x: 400, y: 300 },
        { ancho: 220, alto: 160 },
        { ancho: 1280, alto: 800 }
      );
      expect(pos).toEqual({ x: 400, y: 300 });
    });

    test('cerca del borde derecho se ajusta hacia la izquierda', () => {
      const pos = calcularPosicionMenu(
        { x: 1200, y: 200 },
        { ancho: 220, alto: 160 },
        { ancho: 1280, alto: 800 },
        12
      );
      expect(pos.x).toBe(1280 - 220 - 12);
      expect(pos.y).toBe(200);
    });

    test('cerca del borde inferior se ajusta hacia arriba', () => {
      const pos = calcularPosicionMenu(
        { x: 300, y: 750 },
        { ancho: 220, alto: 160 },
        { ancho: 1280, alto: 800 },
        12
      );
      expect(pos.x).toBe(300);
      expect(pos.y).toBe(800 - 160 - 12);
    });

    test('cerca del borde superior/izquierdo respeta el margen', () => {
      const pos = calcularPosicionMenu(
        { x: -10, y: 2 },
        { ancho: 220, alto: 160 },
        { ancho: 1280, alto: 800 },
        12
      );
      expect(pos.x).toBe(12);
      expect(pos.y).toBe(12);
    });
  });
});
