# Runtime de Unicorn Studio (figura ASCII del login)

Descargado el 6 dic 2026, a pedido de Jared, para que la figura funcione sin CDN (la CSP de Tauri solo admite `script-src 'self'`).

| Archivo | Origen | SHA-256 |
| --- | --- | --- |
| `unicornStudio.umd.js` (v1.4.33) | https://cdn.jsdelivr.net/gh/hiunicornstudio/unicornstudio.js@v1.4.33/dist/unicornStudio.umd.js | 6d507e9c4cf82bd660de8f12d86283a38740c2f500fe4c1a8c1df706ccf00d77 |
| `escena-OMzqyUv6M3kSnv0JeAtC.json` (original) | https://storage.googleapis.com/unicornstudio-production/embeds/OMzqyUv6M3kSnv0JeAtC | 9fa6e3c9613ae17e89d34d210d41ec590dfcc8ba93c9248a64696741063d3fe6 |
| `escena-local.json` | La misma escena, con las 3 URL de imágenes cambiadas a `/vendor/unicornstudio/recursos/` | 7b86fd5cbac51f3834f4d1618f4ff7a9f834183f32fb32c3dcd3f0219b63b267 |
| `recursos/1aa.png`, `recursos/circles.png`, `recursos/free_user_logo.png` | https://assets.unicorn.studio/… (las rutas están en la escena original) | — |

## Licencia
La licencia es **propietaria** (UNCRN LLC). Solo se permite usarla para integrar proyectos legítimos de Unicorn Studio.

Prohíbe:
- quitar o alterar la marca de agua y los avisos;
- crear obras derivadas del runtime;
- hacer ingeniería inversa.

La escena es de plan gratuito (`options.freePlan: true`, `includeLogo: true`). Por eso **el logo «Made with Unicorn Studio» debe quedar visible**: no se oculta con CSS ni con JS, ni se recorta el canvas para taparlo. Para quitarlo haría falta un plan de pago, con la escena en la cuenta de Jared.

## Uso
La versión 1.4.33 admite un JSON propio con `data-us-project-src` o con `addScene({ filePath })`. Quimera lee `escena-local.json` y entrega a `filePath` el ID de un nodo local con el JSON. Esto permite verificar la respuesta antes de iniciar WebGL y destruir la escena individual al salir del login.

El runtime también agrega una marca HTML con la imagen de `https://assets.unicorn.studio/media/made_in_us_small_web.svg`. Durante la microtarea de montaje, Quimera resuelve esa URL exacta al arte oficial de `recursos/free_user_logo.png` antes de que el WebView haga la solicitud. El crédito HTML y la marca de la escena se conservan. El UMD se distribuye con los mismos bytes del archivo original.
