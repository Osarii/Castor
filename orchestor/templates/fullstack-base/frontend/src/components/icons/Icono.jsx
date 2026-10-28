import React from 'react';

// Íconos propios de trazo (24×24, trazo 1.75). Dibujados para Castor; no copian ningún set externo.
// Uso: <Icono nombre="libro" /> — decorativo por defecto (aria-hidden). Pasa `titulo` si el ícono va solo.
const TRAZOS = {
  inicio: <><path d="M4 11.5 12 5l8 6.5" /><path d="M6 10v9h12v-9" /><path d="M10 19v-5h4v5" /></>,
  libro: <><path d="M5 5.5A1.5 1.5 0 0 1 6.5 4H19v14H6.5A1.5 1.5 0 0 0 5 19.5z" /><path d="M5 19.5A1.5 1.5 0 0 0 6.5 21H19v-3" /><path d="M9 8h6" /></>,
  usuarios: <><circle cx="9" cy="8.5" r="3.5" /><path d="M3 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5" /><path d="M16 5.2a3.5 3.5 0 0 1 0 6.6" /><path d="M18 14.8c1.8.7 3 2.5 3 5.2" /></>,
  usuario: <><circle cx="12" cy="8" r="4" /><path d="M4.5 20.5c0-3.8 3.4-6.5 7.5-6.5s7.5 2.7 7.5 6.5" /></>,
  intercambio: <><path d="M4 8h13" /><path d="m14 4.5 3.5 3.5L14 11.5" /><path d="M20 16H7" /><path d="m10 12.5-3.5 3.5 3.5 3.5" /></>,
  grafico: <><path d="M4 4v16h16" /><path d="M8 15v-3" /><path d="M12 15V8" /><path d="M16 15v-5" /></>,
  paquete: <><path d="m12 3 8 4.5v9L12 21l-8-4.5v-9z" /><path d="m4 7.5 8 4.5 8-4.5" /><path d="M12 12v9" /></>,
  lista: <><path d="M9 6h11" /><path d="M9 12h11" /><path d="M9 18h11" /><circle cx="5" cy="6" r="1" /><circle cx="5" cy="12" r="1" /><circle cx="5" cy="18" r="1" /></>,
  calendario: <><rect x="4" y="5" width="16" height="15" rx="2" /><path d="M4 10h16" /><path d="M8.5 3v4" /><path d="M15.5 3v4" /></>,
  dinero: <><rect x="3" y="6" width="18" height="12" rx="2" /><circle cx="12" cy="12" r="2.5" /><path d="M6.5 9.5v.01" /><path d="M17.5 14.5v.01" /></>,
  documento: <><path d="M7 3h7l5 5v13H7z" /><path d="M14 3v5h5" /><path d="M10 13h6" /><path d="M10 17h4" /></>,
  carpeta: <><path d="M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z" /></>,
  etiqueta: <><path d="M3 12V4h8l9.5 9.5-8 8z" /><circle cx="7.5" cy="8.5" r="1.25" /></>,
  tienda: <><path d="M4 9.5 5.5 4h13L20 9.5" /><path d="M4 9.5a2.7 2.7 0 0 0 5.3 0 2.7 2.7 0 0 0 5.4 0 2.7 2.7 0 0 0 5.3 0" /><path d="M5.5 12v8h13v-8" /></>,
  ajustes: <><circle cx="12" cy="12" r="3" /><path d="M12 3v3" /><path d="M12 18v3" /><path d="m4.2 7.5 2.6 1.5" /><path d="m17.2 15 2.6 1.5" /><path d="m4.2 16.5 2.6-1.5" /><path d="m17.2 9 2.6-1.5" /></>,
  paleta: <><path d="M12 3a9 9 0 1 0 0 18c1.4 0 2-1 1.5-2.2-.6-1.4.3-2.8 1.8-2.8H18a3 3 0 0 0 3-3c0-5.5-4-10-9-10z" /><circle cx="7.5" cy="11" r="1" /><circle cx="10.5" cy="7" r="1" /><circle cx="15" cy="7.5" r="1" /></>,
  plantilla: <><rect x="4" y="4" width="16" height="16" rx="2" /><path d="M4 9.5h16" /><path d="M10 9.5V20" /></>,
  info: <><circle cx="12" cy="12" r="9" /><path d="M12 11v5" /><path d="M12 8v.01" /></>,
  alerta: <><path d="M12 4 2.8 19.5h18.4z" /><path d="M12 10v4" /><path d="M12 17v.01" /></>,
  check: <><path d="m5 12.5 4.5 4.5L19 7.5" /></>,
  mas: <><path d="M12 5v14" /><path d="M5 12h14" /></>,
  buscar: <><circle cx="11" cy="11" r="6.5" /><path d="m16 16 4 4" /></>,
  menu: <><path d="M4 7h16" /><path d="M4 12h16" /><path d="M4 17h16" /></>,
  cerrar: <><path d="m6 6 12 12" /><path d="M18 6 6 18" /></>,
  sol: <><circle cx="12" cy="12" r="4" /><path d="M12 2.5v2" /><path d="M12 19.5v2" /><path d="M2.5 12h2" /><path d="M19.5 12h2" /><path d="m5.3 5.3 1.4 1.4" /><path d="m17.3 17.3 1.4 1.4" /><path d="m5.3 18.7 1.4-1.4" /><path d="m17.3 6.7 1.4-1.4" /></>,
  luna: <><path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" /></>,
  flecha: <><path d="M5 12h14" /><path d="m13 6 6 6-6 6" /></>,
  bandeja: <><path d="M3 13.5 5.5 5h13l2.5 8.5V19H3z" /><path d="M3 13.5h5l1.5 2.5h5l1.5-2.5h5" /></>,
};

export const NOMBRES_ICONOS = Object.keys(TRAZOS);

export function Icono({ nombre, tamano = 18, titulo, className = '' }) {
  const trazo = TRAZOS[nombre] || TRAZOS.documento;
  const accesible = titulo ? { role: 'img', 'aria-label': titulo } : { 'aria-hidden': true };
  return (
    <svg
      className={`icono ${className}`.trim()}
      width={tamano}
      height={tamano}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
      focusable="false"
      {...accesible}
    >
      {trazo}
    </svg>
  );
}

export default Icono;
