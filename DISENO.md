# Castor · aplicación de escritorio del FDE — diseño

Actualizado: 2026-11-17. Prototipo en `prototipo/`. Maquetas de referencia: `direcciones/` (A, B y C) y `mockup-v4/` (no borrar).

## Dirección elegida: C «Taller»

Lienzo protagonista, al estilo de Flora o Figma Weave. Las barras flotan como islas sobre el lienzo, los nodos llevan mini vistas (ondas, listas, esquemas) y el panel es un tablero de bloques de distintos tamaños. Fuerte en oscuro y también cálido en claro (crema).

- **Lienzo:** una tarjeta por proyecto con su nombre y estado. Al pasar el ratón, un mini resumen; con clic se despliegan las etapas conectadas (una abierta a la vez). Mientras hay un proyecto abierto, los demás se atenúan y no muestran resumen. Cada etapa tiene su propio resumen al pasar el ratón. Clic en el fondo o Esc pliega el proyecto.
- **Transcripción → proyecto:** al llegar una entrevista, Castor prepara el proyecto (nombre, necesidad, requisitos, contradicciones, caso parecido) y el FDE lo crea con un clic desde el Panel o Transcripciones.
- **Dispositivos de la cuenta:** la barra de Proyectos se agrupa por equipo («Esta Mac», «PC Windows»), cada uno con su punto de conexión y su conteo, y se puede plegar. Bajo cada proyecto aparecen sus tareas en vivo: girando, hecha, pendiente o error, con hace cuánto. Idea tomada de las apps de agentes con varias máquinas. Para funcionar de verdad necesita la cuenta (rama `claude/castor-cuentas`) y que los equipos se vean por Tailscale.
- **Logos:** `marca/modo-claro-oscuro.png` recortado con fondo transparente (`src/lib/assets/logo-claro.png` y `logo-oscuro.png`); se muestra el del tema activo. El ícono de la app (`marca/icono-app-oscuro-1024.png`) genera `.icns` y `.ico` con `bunx tauri icon`.
- **App de escritorio (Tauri 2, Windows y Mac):** `bunx tauri build --bundles app` crea `src-tauri/target/release/bundle/macos/Castor.app` (4,8 MB). El instalador de Windows (NSIS en español) se compila en una PC con Windows con `bunx tauri build`. Las fuentes van empaquetadas (@fontsource), así que no depende de internet.
- **Castor:** biblioteca PRIVADA. Por debajo del umbral (0,62) se muestra «No encontramos un caso parecido» como terreno nuevo, no como error.

## Tokens (en `prototipo/src/app.css`)

| | Claro (crema) | Oscuro (casi neutro) |
|---|---|---|
| Fondo / isla / bloque | #ECE8DA / #FAF8F0 / #FFFEF9 | #0C0F0E / #141816 / #171C19 |
| Texto 1 / 2 / 3 | #0F2219 / #46584E / #5E6E65 | #EAEFEA / #A9B4AD / #808C85 |
| Acento | lima #7CB342 (relleno), #1E6B43 (texto) | lima #7CB342, #9CCB66 (texto) |
| Avisos | ámbar #B9791E · azul #4F7FA6 | ámbar #E0AA5C · azul #86ADCF |
| Destacado | #0B3D2E (verde de marca) | #15301F |

Marca: #0B3D2E, #1E6B43, #7CB342, #F6F3E8, #8FA89A. Logo: SVG provisional en `ui/Logo.svelte` (falta el vectorial definitivo).

- **Tipografía:** Bricolage Grotesque (títulos 44/700, texto 13.5) y JetBrains Mono para datos, horas y etiquetas (11–11.5, con mayúsculas y espaciado de 0,05em).
- **Espaciado:** base de 4 px (4, 8, 12, 16, 20, 28, 40). Radios de 9, 13 y 18 px; las islas usan 18.
- **Movimiento:**
  - Curvas: `--e-out` cubic-bezier(.22,.8,.2,1) para entradas, `--e-res` (.34,1.3,.5,1) para el rebote suave y `--e-cajon` (.32,.72,0,1) para DEVSEC (0,5 s).
  - Pantallas: fundido de 0,22 s, solo con opacidad.
  - Tema: revelado circular con View Transitions, sin transiciones CSS durante el cambio.
  - Etapas: entrada escalonada de 80 ms.
  - Todo respeta `prefers-reduced-motion`.

## Estructura (Svelte 5 + Bun + Vite; Tauri 2 después)

```
src/
  App.svelte            arma las pantallas desde el registro
  app.css               tokens y base
  lib/
    tipos.ts            tipos del dominio
    estado/             estado global por dominio: navegacion, tema, proyectos (+ propuesta)
    servicios/          contrato Servicios + implementación de ejemplo (aquí se conecta Tauri)
    datos/              datos de EJEMPLO por dominio
    ui/                 piezas reutilizables: Icono, Logo, Nav (indicador), Pantalla, Ondas
    layout/             Barras (Proyectos + DEVSEC) e IslaTop
    modulos/
      registro.ts       lista única de pantallas (añadir una sección = carpeta + 1 línea)
      lienzo/           Svelte Flow: Flujo, geometria.ts (cálculo puro), nodos, Resumen, Herramientas
      panel/ reuniones/ transcripciones/ castor/ propuesta/
```

Reglas:
- Ningún archivo pasa de 950 líneas; `bun run lineas` lo comprueba y `bun run check` lo incluye junto con `svelte-check`. Hoy el más largo tiene unas 140.
- La navegación ocurre dentro de la misma página: la barra, el tema y el indicador nunca se recargan.
- Las pantallas ocultas se «duermen» con `content-visibility` y se precalculan en ratos libres.
- El lienzo usa `$state.raw` y `onlyRenderVisibleElements`.

Para usarlo: `bun install`, luego `bun run dev` (http://127.0.0.1:5199), `bun run build` y `bun run check`.

## Rendimiento (medido dentro de la app real, WebKit en Mac Intel)

- Solo se montan la pantalla activa, el Lienzo y el Panel. Estos dos quedan «dormidos» con `content-visibility`, para conservar su estado y que DEVSEC abra al instante. Memoria gráfica: de 339 MB a unos 90 MB.
- El cambio de sección es instantáneo, sin fundido; el movimiento lo da el indicador. Los bloques del tablero llevan una sombra fina (`--sombra-blq`) y la sombra grande queda solo para lo que flota. Las ondas de audio son un único trazo SVG.
- Diagnóstico de fluidez dentro de la app: `VITE_DIAG=1 bunx tauri build --bundles app`, que recorre la navegación sola y muestra el peor cuadro de cada acción. Último resultado: abrir DEVSEC 57–81 ms y cambiar de sección 25–49 ms, con un solo cuadro lento (antes 114–187 ms y 28–136 ms).
- Compilar consume mucho procesador. El perfil de release usa `lto = "thin"` para no recalentar el Mac.

## Pendiente

- Conectar `servicios/` a Tauri 2 (comandos `invoke`): cuenta, dispositivos reales y estado en línea por Tailscale.
- Compilar el instalador de Windows en la PC y probarlo allí (WebView2).
- Logo vectorial definitivo: hoy son recortes de un PNG, y el ícono grande de la app se ve algo suave.
- Atribución de Svelte Flow: se muestra; solo puede ocultarse con la licencia Pro.
- Búsqueda ⌘K, editar o arrastrar etapas con persistencia, reproductor de audio con la transcripción sincronizada y tablas (TanStack Table).
- Decidir si el proyecto se crea solo al llegar la transcripción (con deshacer) o con un clic, como ahora.
- Probar la fluidez en la app de escritorio real. Las medidas se tomaron con Chrome de pruebas y la máquina con carga: van a 60 fps salvo algún tirón suelto al cambiar de tema.
