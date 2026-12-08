# Verificación del encargo 02

## Revisión antes del cambio

- **Armazón y Proyectos.** El registro de comandos y la paleta estaban unificados, pero faltaba la entrada de importación. ⇧⌘N abría Notas desde la paleta. La lista no podía mostrar el origen ni el estado del análisis. El listado principal seguía usando tarjetas para sus grupos.
- **Hoja.** La creación nueva preparaba un repositorio local y un plan de trabajo. Faltaban la selección de origen, el clonado cancelable y el manejo de una copia existente.
- **Proyecto e inspector.** El proyecto mostraba su tablero y el inspector mostraba el repositorio, las propiedades de la fase y los resultados registrados. Faltaban el informe de importación y una revisión de las propuestas antes de crear el objetivo.

## Lista de la skill

«Sí» indica que se comprobó en código, pruebas o contraste. «No se pudo comprobar» incluye interacciones que requieren WebKit en una ventana real y criterios de otros flujos que la pieza no presenta.

| Criterio | Hoja | Informe del proyecto | Inspector | Lista de proyectos y de fuentes |
| --- | --- | --- | --- | --- |
| Estructura sin portada, lema ni tarjetas de promoción | Sí | Sí | Sí | Sí |
| Abre directamente en el trabajo útil | Sí | Sí | Sí | Sí |
| Se identifica la ubicación y la selección en la lista de fuentes | No se pudo comprobar | Sí | Sí | Sí |
| Una acción primaria visible con el token | Sí | Sí | Sí | Sí |
| Las propiedades del objeto van en el inspector | No se pudo comprobar | Sí | Sí | Sí |
| Áreas separadas por líneas o superficies | Sí | Sí | Sí | No |
| Ajustes vive en su ventana | Sí | Sí | Sí | Sí |
| Cursor de flecha en controles de escritorio | Sí | Sí | Sí | Sí |
| Barras, títulos y controles sin selección accidental | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Datos útiles seleccionables y copiables | Sí | Sí | Sí | No se pudo comprobar |
| Ventana sin rebote ni zoom de teclado o gesto | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Arrastre de barra y semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Menú contextual nativo útil en objetos | No se pudo comprobar | No | Sí | Sí |
| Menú nativo y atajo para abrir la importación | Sí | No se pudo comprobar | No se pudo comprobar | Sí |
| Operación por teclado con flechas, retorno, Esc, ⌘K, ⌘F y ⌘, donde aplica | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Foco con `:focus-visible` | Sí | Sí | Sí | Sí |
| Atenuación al perder el foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Tema, transparencia y movimiento reducido | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Entrada sin spinner de navegación ni recarga | Sí | Sí | Sí | Sí |
| Navegación en 150 ms o menos | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Esperas y errores localizados | Sí | Sí | Sí | Sí |
| Decisión, ejecución y VERIFIED se distinguen | No se pudo comprobar | Sí | Sí | Sí |
| Agente en trabajo, reposo o revisión con estado real | No se pudo comprobar | Sí | Sí | No se pudo comprobar |
| Decisión con objetivo, criterios y alcance antes de aprobar | No se pudo comprobar | Sí | Sí | No se pudo comprobar |
| Veredicto, evidencia y enlace al diff | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Diff separa ruido y admite notas por línea | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Salida técnica plegada y disponible | No se pudo comprobar | Sí | Sí | No se pudo comprobar |
| Modelo, rama, contexto y bloqueo visibles cuando hay dato | No se pudo comprobar | Sí | Sí | No se pudo comprobar |
| Consumo con separación entre caché y gasto nuevo | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Colores con tokens | Sí | Sí | Sí | Sí |
| Acento reservado para foco, selección, acción o atención | Sí | Sí | Sí | Sí |
| Movimiento expresivo localizado y sin bloquear la navegación | Sí | Sí | Sí | Sí |
| Interfaz de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí | Sí | Sí |
| Datos reales y ausencia explícita | Sí | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí | Sí |
| Español neutro | Sí | Sí | Sí | Sí |
| Roles y contraste | Sí | Sí | Sí | Sí |
| Límite de líneas y dependencias existentes | Sí | Sí | Sí | Sí |

La lista principal conserva la presentación agrupada de la fase anterior. El informe deja sus hallazgos como texto seleccionable. El menú de repositorio de la lista de fuentes y las acciones del inspector usan los controles nativos existentes. Para la hoja y el progreso se confirmaron las APIs de [Dialog](https://v2.tauri.app/plugin/dialog/), [eventos](https://v2.tauri.app/reference/javascript/api/namespaceevent/) y [Emitter de Tauri 2.12.6](https://docs.rs/tauri/2.12.6/tauri/trait.Emitter.html). Los enlaces externos usan [Opener](https://v2.tauri.app/plugin/opener/).

GitHub agrupa el acceso de lectura y escritura a repositorios privados en el permiso OAuth `repo`. La hoja lo pide tras una acción explícita si falla el acceso y usa la sesión para el clonado. [Permisos OAuth de GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)

## Prueba manual con un repositorio público pequeño

1. En una compilación aislada de Quimera, abrir **Archivo → Agregar proyecto existente…** con ⇧⌘N. Repetir desde ⌘K y desde **Todos los proyectos**.
2. Pegar `https://github.com/octocat/Hello-World`, elegir un agente con sesión activa y agregar. Confirmar que aparece el progreso de Git, que se abre el proyecto y que la rama empieza por `quimera/mejoras-`. Volver a importar para comprobar **Usar la copia existente** y **Crear otra copia**.
3. Abrir el inspector y comprobar el origen, la URL, el informe y las acciones **Abrir en GitHub**, **Mostrar en Finder** y **Abrir en editor**. El repositorio es pequeño y el informe debe indicar si detectó pruebas. Si el agente propone fases, escoger una o varias, editar un objetivo y aceptar. Comprobar que cada fase espera su aprobación y que el auditor precede a VERIFIED.
4. Para comprobar la cancelación con mayor margen, iniciar una copia de un repo de mayor tamaño y cancelar mientras Git recibe objetos. Reintentar y comprobar que la carpeta parcial no se ofrece como copia reutilizable.
5. Como control local, importar una carpeta Git propia y una carpeta de archivos regulares. Comprobar que la carpeta de origen conserva sus archivos y su rama.

En esta ejecución, Git no pudo resolver `github.com` al consultar el HEAD público. La apertura de un puerto loopback para el puente de UI devolvió `EPERM`. La importación de carpetas, reutilización, cancelación, rama y validaciones del informe sí se comprobaron en pruebas locales. Quedan pendientes la ejecución completa del flujo público, OAuth privado y las comprobaciones nativas de foco, gestos y tiempos.
