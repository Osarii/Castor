/**
 * @fileoverview Catálogo estático de Style Packs propios de Castor.
 * Datos planos. Antes se generaban desde archivos .sp; el formato se retiró
 * (ver orchestor/docs/estilos-sp-descartado.md) y estos valores son el resultado
 * de esa conversión, sin cambios.
 *
 * `variables_css` mapea cada token a su valor para resolver var(--token) en el validador.
 */

/**
 * @typedef {Object} StylePack
 * @property {string} id
 * @property {string} nombre
 * @property {string} autor
 * @property {'personal'|'comercial'|'agencia'} licencia
 * @property {number} precio_usd
 * @property {string} descripcion
 * @property {Object} tokens
 * @property {Object} reglas
 * @property {string} ejemplo
 * @property {Object<string,string>} variables_css
 */

export const CASTOR_MINIMAL = Object.freeze({
  "id": "castor-minimal",
  "nombre": "Castor Minimal",
  "autor": "Taller Castor",
  "licencia": "personal",
  "precio_usd": 0,
  "descripcion": "Sistema austero y ligero, enfocado en legibilidad serena, contrastes equilibrados y amplios espacios en blanco para lectura fluida.",
  "tokens": {
    "colores": {
      "fondo": "#fbfbfb",
      "superficie": "#ffffff",
      "borde": "#e5e7eb",
      "texto": "#111827",
      "texto_atenuado": "#6b7280",
      "primario": "#18181b",
      "secundario": "#f3f4f6",
      "acento": "#2563eb",
      "permitidos": [
        "#fbfbfb",
        "#ffffff",
        "#e5e7eb",
        "#111827",
        "#6b7280",
        "#18181b",
        "#f3f4f6",
        "#2563eb"
      ]
    },
    "fuentes": {
      "principal": "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
      "encabezados": "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
      "codigo": "'JetBrains Mono', 'SF Mono', Menlo, monospace",
      "permitidas": [
        "Inter",
        "system-ui",
        "-apple-system",
        "BlinkMacSystemFont",
        "Segoe UI",
        "Roboto",
        "sans-serif",
        "JetBrains Mono",
        "SF Mono",
        "Menlo",
        "monospace"
      ]
    },
    "espaciado": [
      0,
      4,
      8,
      12,
      16,
      24,
      32,
      48,
      64
    ],
    "radios": [
      0,
      4,
      6,
      8,
      9999
    ],
    "ancho_maximo": 1040
  },
  "reglas": {
    "verificables": [
      "Todo contenedor principal debe respetar un max-width de 1040px y centrarse con margin auto.",
      "El radio de esquinas no debe superar 8px excepto en botones píldora (9999px).",
      "Utilizar únicamente la escala de espaciado en múltiplos de 4px (máximo 64px).",
      "Los textos secundarios deben utilizar exclusivamente el color #6b7280.",
      "Usar exclusivamente la familia de fuentes Inter o sus fuentes de respaldo del sistema."
    ],
    "evitar": [
      "Evitar sombras difusas pronunciadas o multicolores (usar solo bordes de 1px con #e5e7eb).",
      "Evitar fondos oscuros en áreas principales o colores saturados fuera de #2563eb.",
      "No usar más de un nivel de anidamiento de tarjetas.",
      "No mezclar más de dos familias tipográficas en una misma vista.",
      "No emplear animaciones bruscas o mayores a 200ms de duración."
    ]
  },
  "ejemplo": "<div style=\"max-width: 1040px; margin: 0 auto; padding: 24px; background: #ffffff; color: #111827; border: 1px solid #e5e7eb; border-radius: 8px;\">\n  <h1 style=\"font-family: Inter, sans-serif; font-size: 24px; font-weight: 600; margin-bottom: 8px; color: #111827;\">Diseño esencial</h1>\n  <p style=\"color: #6b7280; font-size: 14px; margin-bottom: 16px;\">Interfaces claras construidas con foco en el contenido y jerarquía calmada.</p>\n  <button style=\"background: #18181b; color: #ffffff; padding: 8px 16px; border-radius: 6px; border: none; font-size: 14px; font-weight: 500;\">Comenzar</button>\n</div>",
  "variables_css": {
    "ancho.max": "1040px",
    "ancho_maximo": "1040",
    "color.acento": "#2563eb",
    "color.borde": "#e5e7eb",
    "color.fondo": "#fbfbfb",
    "color.permitidos": "#fbfbfb,#ffffff,#e5e7eb,#111827,#6b7280,#18181b,#f3f4f6,#2563eb",
    "color.primario": "#18181b",
    "color.secundario": "#f3f4f6",
    "color.superficie": "#ffffff",
    "color.texto": "#111827",
    "color.texto_atenuado": "#6b7280",
    "espaciado": "0,4,8,12,16,24,32,48,64",
    "espacio.1": "4px",
    "espacio.2": "8px",
    "espacio.3": "12px",
    "espacio.4": "16px",
    "espacio.6": "24px",
    "espacio.8": "32px",
    "fuente.codigo": "'JetBrains Mono', 'SF Mono', Menlo, monospace",
    "fuente.encabezados": "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
    "fuente.permitidas": "Inter,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,sans-serif,JetBrains Mono,SF Mono,Menlo,monospace",
    "fuente.principal": "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
    "radio.l": "8px",
    "radio.m": "6px",
    "radio.pill": "9999px",
    "radio.s": "4px",
    "radios": "0,4,6,8,9999"
  }
});

export const CASTOR_AUREA = Object.freeze({
  "id": "castor-aurea",
  "nombre": "Castor Áurea",
  "autor": "Estudio Cantera",
  "licencia": "comercial",
  "precio_usd": 29,
  "descripcion": "Identidad editorial de alto impacto para estudios de arquitectura y diseño: paleta mineral cálida, tipografía serif en títulos y retículas solemnes.",
  "tokens": {
    "colores": {
      "fondo": "#f6f3ee",
      "superficie": "#ede8df",
      "borde": "#d8d0c2",
      "texto": "#1c1917",
      "texto_atenuado": "#78716c",
      "primario": "#292524",
      "secundario": "#e7e0d3",
      "acento": "#b45309",
      "permitidos": [
        "#f6f3ee",
        "#ede8df",
        "#d8d0c2",
        "#1c1917",
        "#78716c",
        "#292524",
        "#e7e0d3",
        "#b45309"
      ]
    },
    "fuentes": {
      "principal": "'Newsreader', 'Georgia', serif",
      "encabezados": "'Newsreader', 'Playfair Display', 'Georgia', serif",
      "codigo": "'JetBrains Mono', monospace",
      "permitidas": [
        "Newsreader",
        "Playfair Display",
        "Georgia",
        "serif",
        "JetBrains Mono",
        "monospace"
      ]
    },
    "espaciado": [
      0,
      8,
      16,
      24,
      32,
      48,
      64,
      96,
      128
    ],
    "radios": [
      0,
      2,
      4
    ],
    "ancho_maximo": 1280
  },
  "reglas": {
    "verificables": [
      "El ancho máximo de sección es de 1280px con espaciado generoso (mínimo 48px vertical).",
      "Los radios de borde deben ser estrictamente planos o sutiles: máximo 4px (evitar píldoras redondeadas).",
      "Los encabezados principales (H1, H2) deben renderizarse con fuentes con remates (serif/Georgia/Newsreader).",
      "Usar bordes tonales cálidos (#d8d0c2) en lugar de líneas negras duras."
    ],
    "evitar": [
      "Evitar botones con bordes circulares o esquinas con radio superior a 4px.",
      "Evitar fuentes sans-serif genéricas en títulos y destacados.",
      "No usar sombras flotantes artificiales; la profundidad se logra mediante capas tonales.",
      "No utilizar colores fluorescentes o neón en ningún componente."
    ]
  },
  "ejemplo": "<div style=\"max-width: 1280px; margin: 0 auto; padding: 48px 32px; background: #ede8df; color: #1c1917; border: 1px solid #d8d0c2; border-radius: 2px;\">\n  <span style=\"color: #b45309; font-size: 11px; text-transform: uppercase; letter-spacing: 0.12em; font-weight: 600;\">Monografía · Edición II</span>\n  <h1 style=\"font-family: Georgia, serif; font-size: 32px; font-weight: 400; letter-spacing: -0.02em; margin: 12px 0 16px; color: #1c1917;\">Arquitectura Silenciosa</h1>\n  <p style=\"color: #78716c; font-size: 16px; line-height: 1.6; max-width: 640px; margin-bottom: 32px; font-family: Georgia, serif;\">Proyectos concebidos desde la materia noble, la sombra meditada y la quietud espacial.</p>\n  <button style=\"background: #292524; color: #f6f3ee; padding: 12px 24px; border-radius: 2px; border: none; font-family: Georgia, serif; font-size: 14px;\">Explorar obras</button>\n</div>",
  "variables_css": {
    "ancho.max": "1280px",
    "ancho_maximo": "1280",
    "color.acento": "#b45309",
    "color.borde": "#d8d0c2",
    "color.fondo": "#f6f3ee",
    "color.permitidos": "#f6f3ee,#ede8df,#d8d0c2,#1c1917,#78716c,#292524,#e7e0d3,#b45309",
    "color.primario": "#292524",
    "color.secundario": "#e7e0d3",
    "color.superficie": "#ede8df",
    "color.texto": "#1c1917",
    "color.texto_atenuado": "#78716c",
    "espaciado": "0,8,16,24,32,48,64,96,128",
    "espacio.1": "8px",
    "espacio.2": "16px",
    "espacio.3": "24px",
    "espacio.4": "32px",
    "espacio.6": "48px",
    "espacio.8": "64px",
    "fuente.codigo": "'JetBrains Mono', monospace",
    "fuente.encabezados": "'Newsreader', 'Playfair Display', 'Georgia', serif",
    "fuente.permitidas": "Newsreader,Playfair Display,Georgia,serif,JetBrains Mono,monospace",
    "fuente.principal": "'Newsreader', 'Georgia', serif",
    "radio.l": "4px",
    "radio.m": "4px",
    "radio.pill": "4px",
    "radio.s": "2px",
    "radios": "0,2,4"
  }
});

export const CASTOR_MONOLITO = Object.freeze({
  "id": "castor-monolito",
  "nombre": "Castor Monolito Técnico",
  "autor": "Laboratorio Castor",
  "licencia": "agencia",
  "precio_usd": 49,
  "descripcion": "Modo oscuro de alta densidad informativa para consolas de observabilidad, telemetría de agentes y paneles de ingeniería con acentos cian y ámbar.",
  "tokens": {
    "colores": {
      "fondo": "#090d16",
      "superficie": "#0f172a",
      "borde": "#1e293b",
      "texto": "#e2e8f0",
      "texto_atenuado": "#64748b",
      "primario": "#06b6d4",
      "secundario": "#1e293b",
      "acento": "#f59e0b",
      "permitidos": [
        "#090d16",
        "#0f172a",
        "#1e293b",
        "#e2e8f0",
        "#64748b",
        "#06b6d4",
        "#f59e0b",
        "#10b981",
        "#ef4444"
      ]
    },
    "fuentes": {
      "principal": "'JetBrains Mono', 'Fira Code', 'SF Mono', monospace",
      "encabezados": "'JetBrains Mono', monospace",
      "codigo": "'JetBrains Mono', monospace",
      "permitidas": [
        "JetBrains Mono",
        "Fira Code",
        "SF Mono",
        "monospace"
      ]
    },
    "espaciado": [
      0,
      4,
      8,
      12,
      16,
      20,
      24,
      32,
      40
    ],
    "radios": [
      0,
      2,
      4,
      6
    ],
    "ancho_maximo": 1440
  },
  "reglas": {
    "verificables": [
      "Todo texto de métrica o valor tabular debe emplear fuentes monoespaciadas.",
      "El fondo del lienzo debe ser estrictamente #090d16 con paneles en #0f172a.",
      "Los radios no pueden superar 6px para mantener la estética instrumental.",
      "El ancho máximo permitido para la consola es de 1440px.",
      "Los bordes divisorios deben emplear el color #1e293b de 1px de grosor."
    ],
    "evitar": [
      "Evitar fuentes proporcionales sans-serif o serif en paneles de métricas o telemetría.",
      "No usar fondos claros o blancos en ningún componente.",
      "Evitar degradados de múltiples colores o efectos decorativos no funcionales.",
      "No espaciar elementos con márgenes mayores a 40px en vistas compactas."
    ]
  },
  "ejemplo": "<div style=\"max-width: 1440px; margin: 0 auto; padding: 20px; background: #0f172a; color: #e2e8f0; border: 1px solid #1e293b; border-radius: 4px; font-family: 'JetBrains Mono', monospace;\">\n  <div style=\"display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; font-size: 12px;\">\n    <span style=\"color: #06b6d4; font-weight: 600;\">● NODO ACTIVO: agy-worker-01</span>\n    <span style=\"color: #64748b;\">LAT: 14ms · CARGA: 22%</span>\n  </div>\n  <h2 style=\"font-size: 18px; margin: 0 0 8px 0; color: #e2e8f0;\">Consola de Supervisión</h2>\n  <p style=\"color: #64748b; font-size: 13px; margin-bottom: 16px;\">Supervisión continua de ejecuciones de agentes concurrentes.</p>\n  <button style=\"background: #06b6d4; color: #090d16; font-weight: 600; padding: 6px 14px; border-radius: 4px; border: none; font-size: 12px; font-family: monospace;\">Auditar ciclo</button>\n</div>",
  "variables_css": {
    "ancho.max": "1440px",
    "ancho_maximo": "1440",
    "color.acento": "#f59e0b",
    "color.borde": "#1e293b",
    "color.fondo": "#090d16",
    "color.permitidos": "#090d16,#0f172a,#1e293b,#e2e8f0,#64748b,#06b6d4,#f59e0b,#10b981,#ef4444",
    "color.primario": "#06b6d4",
    "color.secundario": "#1e293b",
    "color.superficie": "#0f172a",
    "color.texto": "#e2e8f0",
    "color.texto_atenuado": "#64748b",
    "espaciado": "0,4,8,12,16,20,24,32,40",
    "espacio.1": "4px",
    "espacio.2": "8px",
    "espacio.3": "12px",
    "espacio.4": "16px",
    "espacio.6": "20px",
    "espacio.8": "24px",
    "fuente.codigo": "'JetBrains Mono', monospace",
    "fuente.encabezados": "'JetBrains Mono', monospace",
    "fuente.permitidas": "JetBrains Mono,Fira Code,SF Mono,monospace",
    "fuente.principal": "'JetBrains Mono', 'Fira Code', 'SF Mono', monospace",
    "radio.l": "6px",
    "radio.m": "4px",
    "radio.pill": "6px",
    "radio.s": "2px",
    "radios": "0,2,4,6"
  }
});

export const STYLE_PACKS_CASTOR = Object.freeze([
  CASTOR_MINIMAL,
  CASTOR_AUREA,
  CASTOR_MONOLITO,
]);

export const STYLE_PACKS_POR_ID = Object.freeze({
  [CASTOR_MINIMAL.id]: CASTOR_MINIMAL,
  [CASTOR_AUREA.id]: CASTOR_AUREA,
  [CASTOR_MONOLITO.id]: CASTOR_MONOLITO,
});
