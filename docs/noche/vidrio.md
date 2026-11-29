# Cristal restaurado · Grafito y rojo

Se comparó `7eeb378e` con su padre: la paleta había eliminado los alfa de
`glass.css` aunque seguía aplicando blur. Se restauraron los mismos tokens,
estructura y alfa anteriores, con RGB grafito/blanco de la paleta C. Este
informe sustituye la decisión de superficies opacas de `paleta-c.md`.

- Oscuro: riel/lateral `94`, centro `80`, panel `99`, panel secundario `1c`,
  campo `b8`, navegación `a6`, carril `08`, tarjeta `14`; workspace transparente.
  Bordes y reflejos conservan también sus alfa originales.
- Claro: riel/lateral `94`, centro `80`, panel `99`, navegación `a6`, tarjeta
  `8c`, como antes. Se admite también el selector `data-tema='claro'`.
- Los mismos componentes reciben los tokens compartidos: barras, lateral,
  riel, ventanas, paneles y tarjetas. No se añadieron capas, filtros, recursos,
  dependencias ni lógica de ejecución. Blur sigue en sus capas existentes;
  las ventanas durante el vuelo siguen sólidas y sin blur ni sombra.
- Se conservan las alternativas sólidas de accesibilidad y de motores sin
  soporte de backdrop-filter. Los menús oscuros recuperan su fondo casi opaco
  anterior (`fa`), ahora grafito, para no mezclar texto de lectura superpuesto.

## Contraste y regresión

`src/lib/ui/glass.test.ts` comprueba los alfa exactos, las alternativas sólidas,
los dos selectores claros y el vuelo. Una superficie opaca hace fallar la prueba.
Además compone los colores en sRGB antes de calcular luminancia: texto principal,
secundario, auxiliar y rojo ≥4,5:1 sobre los cinco fondos incorporados de cada
tema, y sobre fotos blancas/negras con la atenuación existente al 80%.
Las tarjetas se evalúan sobre carril y ventana, no sobre un RGB sin alfa.
Se reforzaron únicamente las tintas secundarias y de acento del cristal para
pasar esos casos; no se aumentó ninguna opacidad para conseguir contraste.

Resultados desde `prototipo/`:

- `bun test src`: **396 pasan, 0 fallan**, incluidas seis pruebas nuevas.
- `bun run check`: **0 errores y 0 avisos**; máximo 941 líneas, límite 950.
- `bun run build`: **correcto**.
- Detector de diseño sobre el CSS cambiado y `git diff --check`: sin hallazgos.

## Dudas y límites

Mantener los alfa originales y garantizar AA para cualquier foto sin atenuación
son requisitos incompatibles: una imagen blanca en oscuro o negra en claro
puede reducir el contraste. No se cambió la preferencia de fondo ni se impuso
atenuación; para esos casos sigue disponible reducir transparencia en el sistema
o ajustar la atenuación del fondo. Los bordes translúcidos originales tampoco
certifican 3:1 sobre cualquier contenido; las pruebas sólidas previas se conservan.

Pendiente: inspección visual en WebKit/Tauri y Android real, y medición de
arranque, memoria y fluidez en hardware. No se ejecutaron Playwright ni Chromium,
no se instalaron paquetes ni se modificaron Rust, servicios, credenciales o Git.
