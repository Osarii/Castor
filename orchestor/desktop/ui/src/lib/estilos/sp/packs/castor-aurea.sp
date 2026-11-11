sp 1
version 1.0.0
pack castor-aurea "Castor Áurea"
autor "Estudio Cantera"
licencia comercial
precio 29
descripcion "Identidad editorial de alto impacto para estudios de arquitectura y diseño: paleta mineral cálida, tipografía serif en títulos y retículas solemnes."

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

comp nav 101
  html <header class="sp-nav"><div class="sp-nav-inner"><a href="#" class="sp-nav-marca">{marca}</a><nav class="sp-nav-enlaces" aria-label="Principal">{enlaces}</nav></div></header>
  prop marca texto
  prop enlaces hueco
  css .sp-nav{background:var(--color-superficie);border-bottom:1px solid var(--color-borde);padding:var(--espacio-3) var(--espacio-4);font-family:var(--fuente-principal);box-sizing:border-box}.sp-nav-inner{max-width:var(--ancho-maximo);margin:0 auto;display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:var(--espacio-3)}.sp-nav-marca{color:var(--color-texto);font-weight:700;text-decoration:none;font-size:16px;font-family:var(--fuente-encabezados)}.sp-nav-marca:focus-visible{outline:2px solid var(--color-acento);outline-offset:2px;border-radius:var(--radio-s)}.sp-nav-enlaces{display:flex;gap:var(--espacio-4);align-items:center;flex-wrap:wrap}.sp-nav-enlaces a{color:var(--color-texto-atenuado);text-decoration:none;font-size:14px;transition:color 150ms}.sp-nav-enlaces a:hover{color:var(--color-texto)}.sp-nav-enlaces a:focus-visible{outline:2px solid var(--color-acento);outline-offset:2px;border-radius:var(--radio-s)}@media(prefers-reduced-motion:reduce){.sp-nav-enlaces a{transition:none}}

comp hero 102
  html <section class="sp-hero" aria-label="Presentación"><div class="sp-hero-inner"><div class="sp-hero-copy"><h1 class="sp-hero-titulo">{titulo}</h1><p class="sp-hero-subtitulo">{subtitulo}</p></div><div class="sp-hero-cta">{cta}</div></div></section>
  prop titulo texto
  prop subtitulo texto
  prop cta hueco
  css .sp-hero{background:var(--color-fondo);padding:var(--espacio-8) var(--espacio-4);border-bottom:1px solid var(--color-borde);text-align:left;box-sizing:border-box}.sp-hero-inner{max-width:var(--ancho-maximo);margin:0 auto;display:grid;grid-template-columns:minmax(0,2fr) minmax(180px,1fr);align-items:center;gap:var(--espacio-6)}@media(max-width:640px){.sp-hero-inner{grid-template-columns:1fr}}.sp-hero-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:clamp(26px,5vw,42px);font-weight:700;margin:0 0 var(--espacio-3);line-height:1.2;letter-spacing:-0.02em;word-break:break-word}.sp-hero-subtitulo{color:var(--color-texto-atenuado);font-family:var(--fuente-principal);font-size:clamp(15px,2.5vw,18px);max-width:680px;margin:0 0 var(--espacio-6);line-height:1.6}.sp-hero-cta{display:flex;gap:var(--espacio-3);justify-content:flex-start;flex-wrap:wrap}

comp button.primary 103
  html <a class="sp-btn sp-btn-primary" href="{href}">{texto}</a>
  prop href url
  prop texto texto
  css .sp-btn{display:inline-flex;align-items:center;justify-content:center;font-family:var(--fuente-principal);font-weight:500;text-decoration:none;cursor:pointer;border:1px solid transparent;transition:opacity 150ms,border-color 150ms;text-align:center;min-height:38px;box-sizing:border-box}.sp-btn:focus-visible{outline:2px solid var(--color-acento);outline-offset:2px}.sp-btn-primary{background:var(--color-primario);color:var(--color-fondo);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m);font-size:14px}.sp-btn-primary:hover{opacity:0.9}@media(prefers-reduced-motion:reduce){.sp-btn{transition:none}}
  variante grande css .sp-btn-primary{padding:var(--espacio-3) var(--espacio-6);font-size:16px;min-height:46px}

comp button.ghost 104
  html <a class="sp-btn sp-btn-ghost" href="{href}">{texto}</a>
  prop href url
  prop texto texto
  css .sp-btn-ghost{background:transparent;color:var(--color-texto);border:1px solid var(--color-borde);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m);font-size:14px}.sp-btn-ghost:hover{background:var(--color-secundario);border-color:var(--color-acento)}.sp-btn-ghost:focus-visible{outline:2px solid var(--color-acento);outline-offset:2px}
  variante grande css .sp-btn-ghost{padding:var(--espacio-3) var(--espacio-6);font-size:16px;min-height:46px}

comp card.proyecto 105
  html <article class="sp-card"><div class="sp-card-meta"><span class="sp-card-tag">{etiqueta}</span></div><div class="sp-card-body"><h3 class="sp-card-titulo">{titulo}</h3><p class="sp-card-desc">{descripcion}</p></div></article>
  prop etiqueta texto
  prop titulo texto
  prop descripcion texto
  css .sp-card{background:var(--color-superficie);border:1px solid var(--color-borde);border-radius:var(--radio-m);padding:var(--espacio-4);font-family:var(--fuente-principal);display:flex;flex-direction:column;gap:var(--espacio-2);transition:border-color 150ms;box-sizing:border-box}.sp-card:hover{border-color:var(--color-acento)}.sp-card-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:18px;margin:0;font-weight:600}.sp-card-desc{color:var(--color-texto-atenuado);font-size:14px;margin:0;line-height:1.5}.sp-card-meta{margin:0 0 var(--espacio-2)}.sp-card-body{display:flex;flex-direction:column;gap:var(--espacio-2)}.sp-card-tag{display:inline-block;background:var(--color-secundario);color:var(--color-acento);padding:var(--espacio-1) var(--espacio-2);border-radius:var(--radio-s);font-size:12px;font-family:var(--fuente-codigo)}@media(prefers-reduced-motion:reduce){.sp-card{transition:none}}

comp grid 106
  html <div class="sp-grid">{contenido}</div>
  prop contenido hueco
  css .sp-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,280px),1fr));gap:var(--espacio-4);max-width:var(--ancho-maximo);margin:0 auto;padding:var(--espacio-6) var(--espacio-4);box-sizing:border-box}

comp section 107
  html <section class="sp-section"><div class="sp-section-inner"><h2 class="sp-section-titulo">{titulo}</h2><div class="sp-section-contenido">{contenido}</div></div></section>
  prop titulo texto
  prop contenido hueco
  css .sp-section{padding:var(--espacio-6) var(--espacio-4);background:var(--color-fondo);border-bottom:1px solid var(--color-borde);box-sizing:border-box}.sp-section-inner{max-width:var(--ancho-maximo);margin:0 auto}.sp-section-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:clamp(20px,3.5vw,26px);font-weight:600;margin:0 0 var(--espacio-4);letter-spacing:-0.01em}.sp-section-contenido{color:var(--color-texto-atenuado);font-family:var(--fuente-principal);line-height:1.6}

comp badge 108
  html <span class="sp-badge">{texto}</span>
  prop texto texto
  css .sp-badge{display:inline-flex;align-items:center;background:var(--color-secundario);color:var(--color-acento);border:1px solid var(--color-borde);padding:var(--espacio-1) var(--espacio-3);border-radius:var(--radio-pill);font-size:12px;font-family:var(--fuente-codigo);font-weight:500;line-height:1.4}

comp form 109
  html <form class="sp-form"><label class="sp-form-campo"><span class="sp-form-label">{etiqueta_nombre}</span><input class="sp-form-input" type="text" name="nombre" placeholder="{placeholder_nombre}"/></label><label class="sp-form-campo"><span class="sp-form-label">{etiqueta_mensaje}</span><textarea class="sp-form-textarea" rows="4" name="mensaje" placeholder="{placeholder_mensaje}"></textarea></label><button class="sp-btn sp-btn-primary" type="submit">{boton}</button></form>
  prop etiqueta_nombre texto
  prop placeholder_nombre texto
  prop etiqueta_mensaje texto
  prop placeholder_mensaje texto
  prop boton texto
  css .sp-form{background:var(--color-superficie);border:1px solid var(--color-borde);border-radius:var(--radio-m);padding:var(--espacio-6);max-width:540px;width:100%;margin:0 auto;display:flex;flex-direction:column;gap:var(--espacio-4);font-family:var(--fuente-principal);box-sizing:border-box}.sp-form-campo{display:flex;flex-direction:column;gap:var(--espacio-1)}.sp-form-label{font-size:13px;font-weight:500;color:var(--color-texto)}.sp-form-input,.sp-form-textarea{background:var(--color-fondo);border:1px solid var(--color-borde);border-radius:var(--radio-s);padding:var(--espacio-2) var(--espacio-3);color:var(--color-texto);font-family:var(--fuente-principal);font-size:14px;box-sizing:border-box;width:100%;transition:border-color 150ms}.sp-form-input:focus,.sp-form-textarea:focus{outline:none}.sp-form-input:focus-visible,.sp-form-textarea:focus-visible{outline:2px solid var(--color-acento);outline-offset:1px;border-color:transparent}@media(prefers-reduced-motion:reduce){.sp-form-input,.sp-form-textarea{transition:none}}

comp footer 110
  html <footer class="sp-footer"><div class="sp-footer-inner"><p class="sp-footer-texto">{texto}</p></div></footer>
  prop texto texto
  css .sp-footer{background:var(--color-superficie);border-top:1px solid var(--color-borde);padding:var(--espacio-4);text-align:center;font-family:var(--fuente-principal);box-sizing:border-box}.sp-footer-inner{max-width:var(--ancho-maximo);margin:0 auto}.sp-footer-texto{color:var(--color-texto-atenuado);font-size:13px;margin:0;line-height:1.5}
