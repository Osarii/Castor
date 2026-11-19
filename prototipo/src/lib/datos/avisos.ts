// Datos simulados para la bandeja «Necesitan tu decisión».
import type { AvisoFde } from '$lib/tipos';

export const avisosIniciales: AvisoFde[] = [
  {
    id: 'aviso-reparaciones-ferreteria',
    tipo: 'reparaciones',
    trabajoId: 'ferreteria-inventario',
    trabajoNombre: 'Inventario y ventas conectados en una ferretería',
    cliente: 'Ferretería Los Álamos',
    titulo: 'Se agotaron las 3 reparaciones, necesito que decidas',
    detalle:
      'Castor intentó 3 veces ajustar el descuento automático al cobrar y se detuvo para proteger lo ya validado.',
    cuando: 'Hace 6 min',
    leido: false,
    resuelto: false,
    acciones: [
      {
        id: 'revisar',
        etiqueta: 'Lo reviso yo',
        primaria: true,
        resultado: 'Marcado para tu revisión directa en el escritorio.',
      },
      {
        id: 'reintentar',
        etiqueta: 'Reintentar',
        primaria: false,
        resultado: 'Se reiniciaron los 3 intentos automáticos en tu escritorio.',
      },
    ],
  },
  {
    id: 'aviso-aprobacion-clinica',
    tipo: 'aprobacion',
    trabajoId: 'clinica-citas',
    trabajoNombre: 'Agenda de citas y recordatorios para una clínica',
    cliente: 'Clínica San Lucas',
    titulo: 'El cliente aprobó la propuesta',
    detalle:
      'Clínica San Lucas confirmó el alcance y el presupuesto en custodia. Ya puedes arrancar el Hito 1.',
    cuando: 'Hace 28 min',
    leido: false,
    resuelto: false,
    acciones: [
      {
        id: 'aceptar',
        etiqueta: 'Iniciar trabajo',
        primaria: true,
        resultado: 'Trabajo iniciado y sincronizado con tu escritorio.',
      },
      {
        id: 'ver',
        etiqueta: 'Ver detalle',
        primaria: false,
        resultado: 'Abierto para revisar los hitos antes de empezar.',
      },
    ],
  },
  {
    id: 'aviso-empresario-distribuidora',
    tipo: 'empresario',
    trabajoId: 'distribuidora-entregas',
    trabajoNombre: 'Seguimiento de entregas de una distribuidora',
    cliente: 'Distribuidora El Valle',
    titulo: 'Falta una respuesta del empresario',
    detalle:
      'Aún no confirman si los conductores usarán teléfono personal o de la empresa para registrar entregas.',
    cuando: 'Hace 2 h',
    leido: false,
    resuelto: false,
    acciones: [
      {
        id: 'recordar',
        etiqueta: 'Enviar recordatorio',
        primaria: true,
        resultado: 'Recordatorio amable enviado a Distribuidora El Valle.',
      },
      {
        id: 'posponer',
        etiqueta: 'Esperar a mañana',
        primaria: false,
        resultado: 'Pospuesto hasta mañana sin enviar mensajes.',
      },
    ],
  },
];
