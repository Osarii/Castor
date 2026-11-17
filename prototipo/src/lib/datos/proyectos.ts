// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Proyecto } from '$lib/tipos';

export const proyectosIniciales: Proyecto[] = [
  {
    id: 'ferreteria', nombre: 'Ferretería El Roble', iniciales: 'FR', color: '#E0AA5C',
    estado: 'curso', estadoTexto: 'Solución en curso', subtitulo: 'Solución en curso', x: 0, y: 0,
    dispositivo: 'pc', tareas: [{ id: 'f-t1', texto: 'Preparando el piloto de Heredia', estado: 'corriendo', cuando: 'ahora' }, { id: 'f-t2', texto: 'Requisitos revisados', estado: 'hecha', cuando: 'hace 2 h' }],
    resumen: {
      texto: 'Inventario compartido y pedidos al proveedor para dos sucursales.', pasos: 3,
      filas: [{ dt: 'Etapa', dd: '3 de 4 · solución' }, { dt: 'Próximo', dd: 'Reunión hoy, 10:30' }, { dt: 'Ojo', dd: '2 contradicciones abiertas', alerta: true }],
    },
    etapas: [
      { id: 'f1', tipo: 'ENTREVISTA', estado: 'ok', mono: '42:10', titulo: 'Sesión inicial con don Luis', meta: '16 nov · dos pistas', vista: { tipo: 'ondas', semilla: 5, pista: 'fde' },
        resumen: { texto: 'Primera llamada con don Luis y Ana sobre el inventario.', filas: [{ dt: 'Duración', dd: '42 min · dos pistas' }, { dt: 'Resultado', dd: '19 requisitos' }, { dt: 'Ojo', dd: '2 contradicciones', alerta: true }] } },
      { id: 'f2', tipo: 'REQUISITOS', estado: 'ok', mono: '19', titulo: 'Lo que necesita la ferretería', meta: '2 contradicciones abiertas', arista: 'ok',
        vista: { tipo: 'lista', items: [{ texto: 'Inventario en una sola hoja' }, { texto: '¿Viernes o miércoles?', alerta: true }, { texto: 'Pedidos los martes' }] },
        resumen: { texto: 'Lo central: una sola hoja de inventario y pedidos los martes.', filas: [{ dt: 'Claros', dd: '17 de 19' }, { dt: 'Por aclarar', dd: '¿Viernes o miércoles?', alerta: true }] } },
      { id: 'f3', tipo: 'SOLUCIÓN', estado: 'curso', mono: '0,78', titulo: 'Inventario compartido + pedidos', meta: 'A partir de un caso de Castor', arista: 'ok', vista: { tipo: 'esquema' },
        resumen: { texto: 'Hoja compartida con un responsable por día y pedido automático al proveedor.', filas: [{ dt: 'Basada en', dd: 'Inventario en Excel desincronizado (0,78)' }, { dt: 'Avance', dd: '60 %' }] } },
      { id: 'f4', tipo: 'LANZAMIENTO', estado: 'borr', mono: 'FER-04', titulo: 'Piloto listo para lanzar', arista: 'vivo', lanzar: true, vista: { tipo: 'grande', valor: 'Heredia', nota: 'SUCURSAL PILOTO' },
        resumen: { texto: 'Piloto de dos semanas en la sucursal de Heredia.', filas: [{ dt: 'Estado', dd: 'Listo, falta tu visto bueno' }, { dt: 'Riesgo', dd: 'Contradicción sin resolver', alerta: true }] } },
    ],
  },
  {
    id: 'panaderia', nombre: 'Panadería La Espiga', iniciales: 'PE', color: '#7CB342',
    estado: 'ok', estadoTexto: 'En producción', subtitulo: 'En producción', x: 56, y: 180,
    dispositivo: 'mac', tareas: [{ id: 'p-t1', texto: 'Resumen semanal de pedidos', estado: 'hecha', cuando: 'ayer' }],
    resumen: {
      texto: 'Bot de pedidos por WhatsApp. 128 pedidos esta semana.', pasos: 4,
      filas: [{ dt: 'Etapa', dd: '4 de 4 · lanzado' }, { dt: 'Próximo', dd: 'Seguimiento hoy, 17:00' }],
    },
    etapas: [
      { id: 'p1', tipo: 'ENTREVISTA', estado: 'ok', mono: '35:02', titulo: 'Doña Marta y el turno de la mañana', vista: { tipo: 'ondas', semilla: 10, pista: 'emp' },
        resumen: { texto: 'Doña Marta explicó cómo toman hoy los pedidos por WhatsApp.', filas: [{ dt: 'Duración', dd: '35 min' }, { dt: 'Resultado', dd: '11 requisitos, 3 contradicciones' }] } },
      { id: 'p2', tipo: 'SOLUCIÓN', estado: 'ok', mono: '3/3', titulo: 'Bot de pedidos por WhatsApp', meta: 'Contradicciones resueltas', arista: 'ok',
        resumen: { texto: 'Un bot confirma cada pedido y pide el comprobante antes de hornear.', filas: [{ dt: 'Contradicciones', dd: '3 de 3 resueltas' }, { dt: 'Construido en', dd: '6 días' }] } },
      { id: 'p3', tipo: 'EN PRODUCCIÓN', estado: 'ok', titulo: 'Funcionando desde el 9 nov', arista: 'ok', vista: { tipo: 'grande', valor: '128', nota: 'PEDIDOS ESTA SEMANA' },
        resumen: { texto: 'Funciona sin errores desde el 9 de noviembre.', filas: [{ dt: 'Esta semana', dd: '128 pedidos' }, { dt: 'Incidencias', dd: 'Ninguna' }] } },
    ],
  },
  {
    id: 'clinica', nombre: 'Clínica Dental Sonrisa', iniciales: 'CS', color: '#8FA89A',
    estado: 'borr', estadoTexto: 'Borrador', subtitulo: 'Borrador', x: 18, y: 360,
    dispositivo: 'mac', tareas: [{ id: 'c-t1', texto: 'Entrevista con la Dra. Vargas', estado: 'pendiente', cuando: '15:30' }],
    resumen: { texto: 'Agenda y recordatorios de citas sin duplicados.', pasos: 1, filas: [{ dt: 'Etapa', dd: '1 de 4 · entrevista' }, { dt: 'Próximo', dd: 'Entrevista hoy, 15:30' }] },
    etapas: [
      { id: 'c1', tipo: 'ENTREVISTA', estado: 'ent', mono: 'HOY 15:30', titulo: 'Recepción y doctora Vargas',
        resumen: { texto: 'Primera entrevista con recepción y la doctora Vargas.', filas: [{ dt: 'Cuándo', dd: 'Hoy, 15:30' }, { dt: 'Preparado', dd: '3 preguntas sugeridas por Castor' }] } },
      { id: 'c2', tipo: 'BORRADOR', estado: 'borr', titulo: 'Recordatorios sin duplicados',
        resumen: { texto: 'Idea inicial: un solo calendario que envíe un solo aviso.', filas: [{ dt: 'Caso parecido', dd: 'Recordatorios duplicados (0,66)' }, { dt: 'Estado', dd: 'Espera la entrevista' }] } },
    ],
  },
  {
    id: 'taller', nombre: 'Taller Herrera', iniciales: 'TH', color: '#86ADCF',
    estado: 'ent', estadoTexto: 'Por entrevistar', subtitulo: 'Entrevista el jueves', x: 70, y: 540,
    dispositivo: 'pc', tareas: [],
    resumen: { texto: 'Cotizaciones con precios siempre actualizados.', pasos: 0, filas: [{ dt: 'Etapa', dd: 'Sin empezar' }, { dt: 'Próximo', dd: 'Entrevista el jueves, 10:00' }] },
    etapas: [
      { id: 't1', tipo: 'ENTREVISTA', estado: 'ent', mono: 'JUE 10:00', titulo: 'Cotizaciones con precios viejos',
        resumen: { texto: 'Cotizaciones hechas a mano con precios viejos.', filas: [{ dt: 'Cuándo', dd: 'Jueves, 10:00' }, { dt: 'Con', dd: 'Esteban Herrera' }] } },
    ],
  },
];
