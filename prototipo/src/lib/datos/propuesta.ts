// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Propuesta } from '$lib/tipos';

// Proyecto que Castor prepara a partir de la transcripción recibida
export const propuestaFarmacia: Propuesta = {
  transcripcion: 'Farmacia San Rafael',
  cuando: 'HOY 08:30 · 38 MIN · DOS PISTAS',
  datos: [
    { paso: 'nombre', dt: 'Proyecto', dd: 'Farmacia San Rafael', nota: 'Control de vencimientos y reposición de medicamentos' },
    { paso: 'requisitos', dt: 'Requisitos', dd: '14 extraídos', nota: 'Aviso 30 días antes del vencimiento · reposición según ventas · desde la caja actual' },
    { paso: 'contradicciones', dt: 'Por aclarar', dd: '1 contradicción', nota: '¿Revisan el inventario cada lunes o cada quince días?', alerta: true },
    { paso: 'caso', dt: 'Castor', dd: 'Caso parecido · 0,64', nota: 'Inventario en Excel desincronizado entre sucursales' },
  ],
  proyecto: {
    id: 'farmacia', nombre: 'Farmacia San Rafael', iniciales: 'FS', color: '#C7DB9C',
    estado: 'nuevo', estadoTexto: 'Requisitos listos', subtitulo: 'Requisitos listos', x: 34, y: 720, nuevo: true,
    dispositivo: 'pc', tareas: [{ id: 'fa-t1', texto: 'Transcripción de la entrevista', estado: 'hecha', cuando: 'hace 4 min' }, { id: 'fa-t2', texto: 'Buscando casos parecidos', estado: 'corriendo', cuando: 'ahora' }],
    resumen: { texto: 'Control de vencimientos y reposición de medicamentos.', pasos: 2, filas: [{ dt: 'Etapa', dd: '2 de 4 · requisitos' }, { dt: 'Creado', dd: 'Desde la transcripción de hoy' }, { dt: 'Ojo', dd: '1 contradicción', alerta: true }] },
    etapas: [
      { id: 'fa1', tipo: 'ENTREVISTA', estado: 'ok', mono: '38:04', titulo: 'Entrevista con la regente', meta: 'Hoy 08:30 · transcrita sola', vista: { tipo: 'ondas', semilla: 21, pista: 'fde' },
        resumen: { texto: 'Entrevista con la regente de la farmacia sobre vencimientos.', filas: [{ dt: 'Duración', dd: '38 min · dos pistas' }, { dt: 'Resultado', dd: '14 requisitos' }] } },
      { id: 'fa2', tipo: 'REQUISITOS', estado: 'curso', mono: '14', titulo: 'Lo que necesita la farmacia', meta: '1 contradicción abierta', arista: 'ok',
        vista: { tipo: 'lista', items: [{ texto: 'Aviso 30 días antes' }, { texto: '¿Lunes o quincenal?', alerta: true }, { texto: 'Reposición según ventas' }] },
        resumen: { texto: 'Lo central: avisar antes de que algo venza y reponer según lo que se vende.', filas: [{ dt: 'Claros', dd: '13 de 14' }, { dt: 'Por aclarar', dd: '¿Cada lunes o cada quince días?', alerta: true }] } },
    ],
  },
};
