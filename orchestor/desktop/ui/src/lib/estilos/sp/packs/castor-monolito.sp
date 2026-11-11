sp 1
version 1.0.0
pack castor-monolito "Castor Monolito Técnico"
autor "Laboratorio Castor"
licencia agencia
precio 49
descripcion "Modo oscuro de alta densidad informativa para consolas de observabilidad, telemetría de agentes y paneles de ingeniería con acentos cian y ámbar."
incluir componentes

token ancho.max 1440px
token ancho_maximo 1440
token color.acento #f59e0b
token color.borde #1e293b
token color.fondo #090d16
token color.permitidos #090d16,#0f172a,#1e293b,#e2e8f0,#64748b,#06b6d4,#f59e0b,#10b981,#ef4444
token color.primario #06b6d4
token color.secundario #1e293b
token color.superficie #0f172a
token color.texto #e2e8f0
token color.texto_atenuado #64748b
token espaciado 0,4,8,12,16,20,24,32,40
token espacio.1 4px
token espacio.2 8px
token espacio.3 12px
token espacio.4 16px
token espacio.6 20px
token espacio.8 24px
token fuente.codigo "'JetBrains Mono', monospace"
token fuente.encabezados "'JetBrains Mono', monospace"
token fuente.permitidas "JetBrains Mono,Fira Code,SF Mono,monospace"
token fuente.principal "'JetBrains Mono', 'Fira Code', 'SF Mono', monospace"
token radio.l 6px
token radio.m 4px
token radio.pill 6px
token radio.s 2px
token radios 0,2,4,6

regla Todo texto de métrica o valor tabular debe emplear fuentes monoespaciadas.
regla El fondo del lienzo debe ser estrictamente #090d16 con paneles en #0f172a.
regla Los radios no pueden superar 6px para mantener la estética instrumental.
regla El ancho máximo permitido para la consola es de 1440px.
regla Los bordes divisorios deben emplear el color #1e293b de 1px de grosor.

evitar Evitar fuentes proporcionales sans-serif o serif en paneles de métricas o telemetría.
evitar No usar fondos claros o blancos en ningún componente.
evitar Evitar degradados de múltiples colores o efectos decorativos no funcionales.
evitar No espaciar elementos con márgenes mayores a 40px en vistas compactas.
