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
