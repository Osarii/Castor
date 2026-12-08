# Encargo 01c · Verificación de escritorio

«Sí» se apoya en la revisión de código o en una comprobación automatizada. «No» indica un criterio ausente o ajeno a la función de la pantalla. «NC» significa «no se pudo comprobar» en macOS. El sandbox devolvió `EPERM` al intentar enlazar loopback, que el puente de UI necesita. La duración nominal se comprobó por código y la duración observada en el WebView queda pendiente.

| Criterio de la skill | Principal | Ajustes | Conversar |
| --- | --- | --- | --- |
| Sin portada promocional, sombras de tarjeta ni «Ver todos» | Sí en el armazón y Hoy. No en todas las vistas heredadas. | Sí | Sí |
| Abre en trabajo útil | Sí | Sí | Sí |
| Ubicación y selección identificables | Sí | Sí | Sí |
| Una acción primaria con el botón de marca | Sí en Hoy. No en todas las vistas junto al inspector. | No. Algunas categorías agrupan formularios con sus propias primarias. | Sí en Conversar. NC en todas las variantes de Coordinar. |
| Propiedades del objeto en el inspector | Sí | No. Son preferencias. | No. La conversación se abre en el área de trabajo. |
| Divisores y superficies para separar áreas | Sí en el armazón | No en todas las preferencias heredadas | Sí en Conversar |
| Ajustes en su ventana | Sí | Sí | Sí |
| Cursor de flecha en controles y mano en enlaces externos | Sí | Sí | Sí |
| Barras, títulos y botones sin selección de texto | Sí | Sí | Sí |
| Texto útil seleccionable y copiable | Sí | Sí | Sí |
| Sin rebote de ventana ni zoom | NC | NC | NC |
| Barra arrastra y deja semáforos libres | NC | NC | NC |
| Menú contextual nativo útil | NC. Conectado en las filas de entidades. | No | NC. Conectado en el historial. |
| Acciones en menú nativo con su atajo | NC | NC | NC |
| Flechas, Intro, Esc, ⌘K, ⌘F y ⌘, | NC | NC | NC |
| Foco por teclado con `:focus-visible` | Sí | Sí | Sí |
| Atenuación de ventana inactiva | NC | NC | NC |
| Tema y preferencias de transparencia y movimiento | NC | NC | NC |
| Navegación sin spinner ni recarga general | Sí | Sí | Sí |
| Duración real ≤150 ms | NC. Configurada en 128 ms. | NC. Configurada en 128 ms. | NC. Configurada en 128 ms. |
| Carga en su sitio | Sí | Sí | Sí |
| Distingue decisiones, trabajo y VERIFIED | Sí en Hoy y la barra de estado | No | No en el chat |
| Tres estados de agente con datos reales | Sí en Fuentes cuando el motor entrega el dato | No. Registro y configuración. | No en el chat |
| Alcance visible antes de aprobar | Sí para la confirmación y la revisión de fase | No | No |
| Auditor con criterios, evidencia y acceso al diff | Sí en el flujo de fase | No | No |
| Diff que separa ruido y permite notas por línea | Sí en Cambios | No | No |
| Hitos y acceso a la traza completa | Sí en la vista de fase | No | No en el chat |
| Modelo, rama o worktree, contexto y motivo visibles | No en todas las vistas. El inspector muestra las propiedades disponibles. | No | No en el chat |
| Consumo separa caché del gasto nuevo si hay datos | Sí en el resumen de la barra | No en todas las categorías | No |
| Colores con tokens | Sí en las piezas de la fase | Sí en las piezas de la fase | Sí en las piezas de la fase |
| Rojo como acento funcional | Sí | Sí | Sí |
| Animaciones expresivas en su sitio y sin bloquear | NC | NC | NC |
| Interfaz 13 px, metadatos 11–12 px y cifras tabulares | Sí en la barra y lista de fuentes | No en todas las preferencias heredadas | Sí en el historial |
| Datos reales y estados vacíos explícitos | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí |
| Español neutro de Costa Rica | Sí | Sí | Sí |
| Roles accesibles y contraste | Sí en código y en la prueba de contraste. NC en el árbol nativo. | Sí en código y en la prueba de contraste. NC en el árbol nativo. | Sí en código y en la prueba de contraste. NC en el árbol nativo. |
| Archivos de hasta 950 líneas y sin dependencias nuevas | Sí | Sí | Sí |

La columna Principal comprende Hoy, Fuentes, inspector, barra de estado, pestañas de proyecto y hoja de creación. Fuentes usa proyectos, agentes y decisiones reales. Hoy toma decisiones y fases del motor y fechas de la bitácora. El inspector expone las propiedades y la evidencia del objeto seleccionado. La barra toma actividad, verificaciones, cuotas y consumo de sus lecturas existentes. Ajustes emplea las preferencias locales y del sistema y los servicios de agentes y cuotas. Conversar usa el historial local y los datos de proyectos y tareas. El orbe y el dictado conservan sus fuentes y animaciones.
