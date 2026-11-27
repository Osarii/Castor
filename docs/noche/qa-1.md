# Q1 · QA real con MCP, ronda 1

Fecha: 2026-11-27. Entorno: copia de escritorio indicada como activa por la tarea, con servidor MCP `quimera`. Se respetaron las acciones prohibidas; no se enviaron formularios ni se alteraron cuentas, misiones, dispositivos o datos.

## Hallazgo

### Q1-001 · El puente UI no entrega el estado del webview

- **Gravedad:** bloqueante para QA (alta). No se ha demostrado que afecte el uso normal de la app.
- **Pasos:** llamar `ui_snapshot`; llamar `ui_texto`; repetir `ui_snapshot` tras comprobar las capturas.
- **Esperado:** el snapshot devuelve título, URL y elementos visibles; `ui_texto` devuelve el texto de la ventana.
- **Obtenido:** las tres llamadas terminan con HTTP 400, «Tiempo de espera del webview agotado», tras aproximadamente 35 segundos cada una. El servidor MCP sí recibe y contesta la solicitud. En `prototipo/src-tauri/src/ui_bridge/servidor.rs`, ese mensaje corresponde al vencimiento de `eval_with_callback` sin respuesta del webview.
- **Diagnóstico adicional:** `captura_pantalla` de tipo **ventana** con `app: "Quimera"` no encontró el proceso mediante Accesibilidad (`System Events`, error -1719). Con `app: "Castor"` indicó que la app no está abierta o no tiene ventana visible; con `app: "prototipo"` devolvió el mismo error -1719. No se usó captura de tipo URL. El entorno impidió consultar la lista de procesos (`pgrep`: `sysmond service not found`), por lo que no se pudo confirmar si la app está cerrada, colgada, con otro nombre de proceso o si Accesibilidad no ve su ventana.
- **Estado:** sin corrección de código. No hay evidencia suficiente para cambiar el puente o la app sin arriesgar una regresión. Se necesita una ventana visible y funcional del proceso que publica el puente; después, repetir `ui_snapshot` antes de continuar la ronda.

## Cobertura de la ronda

| Área prevista por `docs/tester-ui-casos.md` | Resultado |
| --- | --- |
| Entrada, sesión, shell, navegación y paleta | No verificable: Q1-001. |
| Trabajo, árbol, proyectos, tareas, chat, fases y panel derecho | No verificable: Q1-001. |
| Ajustes, cuentas, actualizaciones, Reuniones, Reportes y Biblioteca | No verificable: Q1-001. |
| Portal público y formularios | No verificable: Q1-001; no se envió ningún formulario. |
| Ventanas, botones, atajos, navegador, temas y texto grande | No verificable: Q1-001. |

No se atribuye a la interfaz ningún fallo adicional: ninguna interacción de UI llegó a ejecutarse ni a observarse por MCP. No se iniciaron ni aprobaron agentes o misiones, ni se realizaron otras acciones mutables prohibidas.

## Dudas para la siguiente ronda

- ¿Qué nombre de proceso debe recibir `captura_pantalla` en esta ejecución de desarrollo? `productName` y título de ventana en `tauri.conf.json` son «Quimera», pero Accesibilidad no encontró ese proceso.
- ¿La ventana sigue abierta y visible, y el webview responde fuera del puente? La respuesta del servidor solo confirma que el puente escucha, no que la ventana esté operativa.
