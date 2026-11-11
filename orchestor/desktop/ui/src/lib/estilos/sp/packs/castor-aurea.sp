sp 1
pack castor-aurea "Castor Áurea"
autor "Estudio Cantera"
licencia comercial
precio 29
descripcion "Identidad editorial de alto impacto para estudios de arquitectura y diseño: paleta mineral cálida, tipografía serif en títulos y retículas solemnes."
incluir componentes

token ancho.max 1280px
token ancho_maximo 1280
token color.acento #b45309
token color.borde #d8d0c2
token color.fondo #f6f3ee
token color.permitidos #f6f3ee,#ede8df,#d8d0c2,#1c1917,#78716c,#292524,#e7e0d3,#b45309
token color.primario #292524
token color.secundario #e7e0d3
token color.superficie #ede8df
token color.texto #1c1917
token color.texto_atenuado #78716c
token espaciado 0,8,16,24,32,48,64,96,128
token espacio.1 8px
token espacio.2 16px
token espacio.3 24px
token espacio.4 32px
token espacio.6 48px
token espacio.8 64px
token fuente.codigo "'JetBrains Mono', monospace"
token fuente.encabezados "'Newsreader', 'Playfair Display', 'Georgia', serif"
token fuente.permitidas "Newsreader,Playfair Display,Georgia,serif,JetBrains Mono,monospace"
token fuente.principal "'Newsreader', 'Georgia', serif"
token radio.l 4px
token radio.m 4px
token radio.pill 4px
token radio.s 2px
token radios 0,2,4

regla El ancho máximo de sección es de 1280px con espaciado generoso (mínimo 48px vertical).
regla Los radios de borde deben ser estrictamente planos o sutiles: máximo 4px (evitar píldoras redondeadas).
regla Los encabezados principales (H1, H2) deben renderizarse con fuentes con remates (serif/Georgia/Newsreader).
regla Usar bordes tonales cálidos (#d8d0c2) en lugar de líneas negras duras.

evitar Evitar botones con bordes circulares o esquinas con radio superior a 4px.
evitar Evitar fuentes sans-serif genéricas en títulos y destacados.
evitar No usar sombras flotantes artificiales; la profundidad se logra mediante capas tonales.
evitar No utilizar colores fluorescentes o neón en ningún componente.
