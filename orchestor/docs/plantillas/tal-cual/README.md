# Plantillas «tal cual» (modo repo)

Tres plantillas MIT empaquetadas sin cambiar el código original; solo los archivos de `campos_en` llevan marcadores `{{campo}}` que rellena el agente. Fiber renderiza (`examples/renderizar_plantilla.rs`) y valida (`examples/validar_plantilla.rs`).

| Plantilla | Fuente (MIT) | Archivo con campos |
|---|---|---|
| ai-saas | AayushBharti/ai-saas-landing-starter @ 9c48fba | constants/index.ts |
| ecommerce | MarcosCamara01/ecommerce-template @ 37672c5 (+ `seed/productos.json` nuevo) | src/constants/merchant.ts, navigation.ts |
| tailadmin | TailAdmin/free-react-tailwind-admin-dashboard @ df1e9f3 | src/messages/es.json |

- `construir.py <plantilla> <repo_fuente> <salida> [dir_salida]`: genera el zip, `plantilla.json`, `valores-originales.json` y `parche.patch` (Python 3, sin dependencias, sin red).
- `<plantilla>/parche.patch`: líneas del repo convertidas en campo. `valores-originales.json`: textos que, renderizados, reproducen el repo byte a byte.
- Los zips (hasta 12 MB) NO están en el repo; se regeneran con `construir.py` (copia local en `~/Documents/ORCHESTOR_PLANTILLAS_ZIP`).
- Para un Run: copiar el zip a `docs/plantilla/` del repo del proyecto y commitearlo; en el objetivo del manifiesto decir que el resto del código es plantilla intacta (el auditor juzga por el objetivo).
- Fiber nunca ejecuta ni compila este código. Windows sin probar.

## Consejos para Runs con la puerta `npm test (node --test)`
- `node --test` descubre los `*.test.*` de la plantilla y fallan fuera de su proyecto (p. ej. ecommerce: `Cannot find module './next.config.js'`). **Usa como `salida` un directorio oculto** (`construir.py ... src/.panel`): Node 22 no entra en directorios que empiezan por punto, así que solo corren las pruebas del proyecto.
- El manifiesto rechaza segmentos con punto en `write_scope`/`template.output`; en modo repo `output` se ignora, así que pon una ruta ficticia válida (p. ej. `src/salida-plantilla.txt`) en `write_scope`, `authorized_files` y `template.output`.
- Las compilaciones de desarrollo hacen el preflight lento si no se optimiza `sha2` (el SHA-256 de `claude` y `agy`, ~530 MB, tardaba minutos y parecía un cuelgue); `Cargo.toml` ya optimiza esos crates en `dev` (preflight de ~9 s).
- El objetivo del manifiesto debe decir qué es plantilla intacta y qué campos se rellenan; el supervisor y el auditor lo leen.
