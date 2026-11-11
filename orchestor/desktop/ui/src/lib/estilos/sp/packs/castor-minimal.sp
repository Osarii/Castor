sp 1
version 1.0.0
pack castor-minimal "Castor Minimal"
autor "Taller Castor"
licencia personal
precio 0
descripcion "Sistema austero y ligero, enfocado en legibilidad serena, contrastes equilibrados y amplios espacios en blanco para lectura fluida."
incluir componentes

token ancho.max 1040px
token ancho_maximo 1040
token color.acento #2563eb
token color.borde #e5e7eb
token color.fondo #fbfbfb
token color.permitidos #fbfbfb,#ffffff,#e5e7eb,#111827,#6b7280,#18181b,#f3f4f6,#2563eb
token color.primario #18181b
token color.secundario #f3f4f6
token color.superficie #ffffff
token color.texto #111827
token color.texto_atenuado #6b7280
token espaciado 0,4,8,12,16,24,32,48,64
token espacio.1 4px
token espacio.2 8px
token espacio.3 12px
token espacio.4 16px
token espacio.6 24px
token espacio.8 32px
token fuente.codigo "'JetBrains Mono', 'SF Mono', Menlo, monospace"
token fuente.encabezados "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif"
token fuente.permitidas "Inter,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,sans-serif,JetBrains Mono,SF Mono,Menlo,monospace"
token fuente.principal "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif"
token radio.l 8px
token radio.m 6px
token radio.pill 9999px
token radio.s 4px
token radios 0,4,6,8,9999

regla Todo contenedor principal debe respetar un max-width de 1040px y centrarse con margin auto.
regla El radio de esquinas no debe superar 8px excepto en botones píldora (9999px).
regla Utilizar únicamente la escala de espaciado en múltiplos de 4px (máximo 64px).
regla Los textos secundarios deben utilizar exclusivamente el color #6b7280.
regla Usar exclusivamente la familia de fuentes Inter o sus fuentes de respaldo del sistema.

evitar Evitar sombras difusas pronunciadas o multicolores (usar solo bordes de 1px con #e5e7eb).
evitar Evitar fondos oscuros en áreas principales o colores saturados fuera de #2563eb.
evitar No usar más de un nivel de anidamiento de tarjetas.
evitar No mezclar más de dos familias tipográficas en una misma vista.
evitar No emplear animaciones bruscas o mayores a 200ms de duración.
