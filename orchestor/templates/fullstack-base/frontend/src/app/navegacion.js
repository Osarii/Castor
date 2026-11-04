// Configuración de la app: nombre y navegación principal.
// Cada página nueva de la app se registra aquí con una ruta, una etiqueta y un ícono;
// `roles: ['admin']` en un enlace lo muestra solo a esos roles
// (nombres disponibles en components/icons/Icono.jsx). La barra lateral se arma sola.
export const APP = {
  nombre: 'Castor App',
  descripcion: 'Proyecto base',
  // Paleta de color activa en <html data-paleta="..."> (violeta, oceano, bosque, arena, pastel-menta, pastel-lavanda, coral).
  paleta: 'violeta',
  // true: toda la app pide iniciar sesión (backend con rutasAuth de lib/auth.js).
  autenticacion: false,
  // usuario ({ nombre, rol }) es opcional: solo para apps sin sesión; con sesión, la barra muestra la persona autenticada.
};

export const NAVEGACION = [
  {
    grupo: 'General',
    enlaces: [
      { to: '/', etiqueta: 'Inicio', icono: 'inicio', exacto: true },
      { to: '/acerca', etiqueta: 'Acerca', icono: 'info' },
    ],
  },
];

// Referencias de la plantilla para quien desarrolla. No son páginas de la app:
// no se muestran en la barra lateral; se llega a ellas desde Inicio.
export const REFERENCIAS_PLANTILLA = [
  { to: '/estilo', etiqueta: 'Guía de estilo', icono: 'paleta' },
  { to: '/patrones/listado', etiqueta: 'Patrones de página', icono: 'plantilla' },
  { to: '/patrones/tablero', etiqueta: 'Tablero con gráficos', icono: 'grafico' },
  { to: '/patrones/crud', etiqueta: 'Gestión completa (CRUD)', icono: 'lista' },
  { to: '/patrones/flujo', etiqueta: 'Proceso por etapas (kanban)', icono: 'intercambio' },
  { to: '/patrones/agenda', etiqueta: 'Agenda y reservas', icono: 'calendario' },
  { to: '/patrones/login', etiqueta: 'Inicio de sesión y roles', icono: 'usuario' },
];
