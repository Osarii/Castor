# Componentes compartidos de Castor Estilos (.sp)
# Estos componentes son reutilizados por todos los Style Packs.
# Su CSS utiliza exclusivamente variables CSS derivadas de tokens.

sp 1
pack componentes "Componentes Compartidos de Castor"
autor "Taller Castor"
licencia personal
precio 0
descripcion "Juego de 10 componentes estándar reutilizables para maquetar interfaces con Style Packs."

comp nav 101
  html <header class="sp-nav"><div class="sp-nav-inner"><a href="#" class="sp-nav-marca">{marca}</a><nav class="sp-nav-enlaces">{enlaces}</nav></div></header>
  css .sp-nav{background:var(--color-superficie);border-bottom:1px solid var(--color-borde);padding:var(--espacio-3) var(--espacio-4);font-family:var(--fuente-principal)}.sp-nav-inner{max-width:var(--ancho-maximo);margin:0 auto;display:flex;align-items:center;justify-content:space-between;gap:var(--espacio-4)}.sp-nav-marca{color:var(--color-texto);font-weight:700;text-decoration:none;font-size:16px;font-family:var(--fuente-encabezados)}.sp-nav-enlaces{display:flex;gap:var(--espacio-4);align-items:center}.sp-nav-enlaces a{color:var(--color-texto-atenuado);text-decoration:none;font-size:14px;transition:color 150ms}.sp-nav-enlaces a:hover{color:var(--color-texto)}

comp hero 102
  html <section class="sp-hero"><div class="sp-hero-inner"><h1 class="sp-hero-titulo">{titulo}</h1><p class="sp-hero-subtitulo">{subtitulo}</p><div class="sp-hero-cta">{cta}</div></div></section>
  css .sp-hero{background:var(--color-fondo);padding:var(--espacio-8) var(--espacio-4);border-bottom:1px solid var(--color-borde);text-align:center}.sp-hero-inner{max-width:var(--ancho-maximo);margin:0 auto;display:flex;flex-direction:column;align-items:center}.sp-hero-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:36px;font-weight:700;margin:0 0 var(--espacio-3);line-height:1.2}.sp-hero-subtitulo{color:var(--color-texto-atenuado);font-family:var(--fuente-principal);font-size:18px;max-width:680px;margin:0 0 var(--espacio-6);line-height:1.5}.sp-hero-cta{display:flex;gap:var(--espacio-3);justify-content:center}

comp button.primary 103
  html <a class="sp-btn sp-btn-primary" href="{href}">{texto}</a>
  css .sp-btn{display:inline-flex;align-items:center;justify-content:center;font-family:var(--fuente-principal);font-weight:500;text-decoration:none;cursor:pointer;border:1px solid transparent;transition:all 150ms}.sp-btn-primary{background:var(--color-primario);color:var(--color-fondo);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m);font-size:14px}.sp-btn-primary:hover{opacity:0.92}
  variante grande css .sp-btn-primary{padding:var(--espacio-3) var(--espacio-6);font-size:16px}

comp button.ghost 104
  html <a class="sp-btn sp-btn-ghost" href="{href}">{texto}</a>
  css .sp-btn-ghost{background:transparent;color:var(--color-texto);border:1px solid var(--color-borde);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m);font-size:14px}.sp-btn-ghost:hover{background:var(--color-secundario)}
  variante grande css .sp-btn-ghost{padding:var(--espacio-3) var(--espacio-6);font-size:16px}

comp card.proyecto 105
  html <article class="sp-card"><h3 class="sp-card-titulo">{titulo}</h3><p class="sp-card-desc">{descripcion}</p><div class="sp-card-meta"><span class="sp-card-tag">{etiqueta}</span></div></article>
  css .sp-card{background:var(--color-superficie);border:1px solid var(--color-borde);border-radius:var(--radio-m);padding:var(--espacio-4);font-family:var(--fuente-principal);display:flex;flex-direction:column;gap:var(--espacio-2)}.sp-card-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:18px;margin:0;font-weight:600}.sp-card-desc{color:var(--color-texto-atenuado);font-size:14px;margin:0;line-height:1.5}.sp-card-meta{margin-top:var(--espacio-2)}.sp-card-tag{display:inline-block;background:var(--color-secundario);color:var(--color-acento);padding:var(--espacio-1) var(--espacio-2);border-radius:var(--radio-s);font-size:12px;font-family:var(--fuente-codigo)}

comp grid 106
  html <div class="sp-grid">{contenido}</div>
  css .sp-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:var(--espacio-4);max-width:var(--ancho-maximo);margin:0 auto;padding:var(--espacio-6) var(--espacio-4)}

comp section 107
  html <section class="sp-section"><div class="sp-section-inner"><h2 class="sp-section-titulo">{titulo}</h2><div class="sp-section-contenido">{contenido}</div></div></section>
  css .sp-section{padding:var(--espacio-6) var(--espacio-4);background:var(--color-fondo);border-bottom:1px solid var(--color-borde)}.sp-section-inner{max-width:var(--ancho-maximo);margin:0 auto}.sp-section-titulo{font-family:var(--fuente-encabezados);color:var(--color-texto);font-size:24px;font-weight:600;margin:0 0 var(--espacio-4)}

comp badge 108
  html <span class="sp-badge">{texto}</span>
  css .sp-badge{display:inline-flex;align-items:center;background:var(--color-secundario);color:var(--color-acento);border:1px solid var(--color-borde);padding:var(--espacio-1) var(--espacio-3);border-radius:var(--radio-pill);font-size:12px;font-family:var(--fuente-codigo);font-weight:500}

comp form 109
  html <form class="sp-form"><div class="sp-form-campo"><label class="sp-form-label">{etiqueta_nombre}</label><input class="sp-form-input" type="text" placeholder="{placeholder_nombre}"/></div><div class="sp-form-campo"><label class="sp-form-label">{etiqueta_mensaje}</label><textarea class="sp-form-textarea" rows="4" placeholder="{placeholder_mensaje}"></textarea></div><button class="sp-btn sp-btn-primary" type="submit">{boton}</button></form>
  css .sp-form{background:var(--color-superficie);border:1px solid var(--color-borde);border-radius:var(--radio-m);padding:var(--espacio-6);max-width:540px;margin:0 auto;display:flex;flex-direction:column;gap:var(--espacio-4);font-family:var(--fuente-principal)}.sp-form-campo{display:flex;flex-direction:column;gap:var(--espacio-1)}.sp-form-label{font-size:13px;font-weight:500;color:var(--color-texto)}.sp-form-input,.sp-form-textarea{background:var(--color-fondo);border:1px solid var(--color-borde);border-radius:var(--radio-s);padding:var(--espacio-2) var(--espacio-3);color:var(--color-texto);font-family:var(--fuente-principal);font-size:14px}.sp-form-input:focus,.sp-form-textarea:focus{outline:2px solid var(--color-acento);border-color:transparent}

comp footer 110
  html <footer class="sp-footer"><div class="sp-footer-inner"><p class="sp-footer-texto">{texto}</p></div></footer>
  css .sp-footer{background:var(--color-superficie);border-top:1px solid var(--color-borde);padding:var(--espacio-4);text-align:center;font-family:var(--fuente-principal)}.sp-footer-inner{max-width:var(--ancho-maximo);margin:0 auto}.sp-footer-texto{color:var(--color-texto-atenuado);font-size:13px;margin:0}
