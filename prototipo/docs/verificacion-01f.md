# Verificación de escritorio · 01f

«Sí» indica revisión de código o una prueba automatizada. «No se pudo comprobar» indica que hace falta ejecutar la app en macOS. El sandbox devolvió `EPERM` al abrir un puerto de loopback para el puente de UI. «No» identifica un criterio ausente o fuera de la función de la pantalla.

Antes del cambio, Agentes usaba una tabla dentro de una tarjeta, carecía de selección por fila y mostraba la configuración personalizada en un acordeón. La detección y el llavero alimentaban la tabla. El diagnóstico de partida enumera las limitaciones de rueda, selección, menú, navegación y estado operativo en su sección Agentes. [Revisión de escritorio](revision-escritorio.md#agentes)

| Criterio de la skill | Agentes, ventana principal | Agentes, Ajustes | Hoja de agente o llave |
| --- | --- | --- | --- |
| Sin portada, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí | Sí |
| Abre en trabajo útil | Sí | Sí | Sí |
| Ubicación y selección identificables | Sí | Sí | Sí |
| Una primaria visible con `--boton-pri` | Sí | Sí | Sí |
| Propiedades del objeto en el inspector | Sí | Sí | No |
| Divisores de 1 px o cambios de superficie | Sí | Sí | Sí |
| Ajustes vive en ventana propia con ⌘, | Sí | Sí | Sí |
| Flecha en controles y mano en enlaces externos | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Barras, títulos y botones sin selección al arrastrar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Rutas, mensajes y errores se pueden seleccionar y copiar | Sí | Sí | Sí |
| Sin rebote elástico ni zoom por atajo o pellizco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Barra de título arrastra y deja libres los semáforos | No se pudo comprobar | No se pudo comprobar | No |
| Clic derecho con menú nativo útil | No se pudo comprobar | No se pudo comprobar | No |
| Acciones en menú nativo con atajo | Sí | No | No |
| ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No |
| Foco visible con teclado | Sí | Sí | Sí |
| Selección y acentos se atenúan sin foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Tema y preferencias de accesibilidad del sistema | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Cambio de vista sin spinner ni recarga | Sí | Sí | Sí |
| Navegación de hasta 150 ms en la app | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Progreso y errores en su lugar | Sí | Sí | Sí |
| Decisión, ejecución y verificación de fases distinguibles | No | No | No |
| Tres estados de agente basados en datos | Sí | Sí | No |
| Vista previa de cambios antes de aprobar | No | No | No |
| Veredicto con criterios, evidencia y enlace al diff | No | No | No |
| Diff con separación de ruido y notas por línea | No | No | No |
| Hitos y traza completa disponibles | No | No | No |
| Modelo, rama o worktree, contexto y bloqueo visibles | No | No | No |
| Distingue caché de gasto nuevo | No | No | No |
| Colores con tokens de `app.css` | Sí | Sí | Sí |
| Cobre para acción, selección, foco o atención | Sí | Sí | Sí |
| Movimiento localizado que no bloquea | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Interfaz de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí | Sí |
| Datos reales y vacíos explícitos | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí |
| Español neutro de Costa Rica | Sí | Sí | Sí |
| Roles accesibles y contraste comprobado | Sí | Sí | Sí |
| Límite de 950 líneas y sin dependencias nuevas | Sí | Sí | Sí |

En Agentes, el registro informa instalación y capacidades. El inspector lee la ruta resuelta del CLI y su versión cuando el ejecutable la devuelve, el estado de acceso del registro y del llavero, los perfiles comprobados y la cuota y el reinicio publicados. Los modelos en uso provienen de los manifiestos de las corridas activas. Los catálogos de DeepSeek, OpenRouter y Ollama provienen de sus servicios. Las opciones del selector de roles aparecen como sugerencias. El motor no publica la cuenta efectiva de todas las corridas. El inspector identifica el perfil consultado y muestra «Sin dato» cuando falta información.

El inventario y el inspector se cargan al entrar en la vista. Las filas entran cuando llega el inventario. La pastilla del motor de movimiento tarda hasta 128 ms y la apertura del inspector, 140 ms nominales. Queda pendiente medir la navegación y comprobar el foco, el arrastre, los menús y los estados de accesibilidad con el WebView de macOS.

Se confirmaron `invoke`, el menú contextual nativo, el selector de archivos y la apertura de guías externas en la documentación de Tauri 2. [Core](https://v2.tauri.app/reference/javascript/api/namespacecore/) · [Menú](https://v2.tauri.app/reference/javascript/api/namespacemenu/) · [Dialog](https://v2.tauri.app/plugin/dialog/) · [Opener](https://v2.tauri.app/plugin/opener/)
