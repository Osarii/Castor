# Verificación del informe de importación · 01l

«Sí» corresponde a una comprobación por código o pruebas. «No» indica un criterio ausente o que corresponde a otra pantalla. «No se pudo comprobar» indica que hace falta verificar en el WebView. La apertura de un puerto local para el puente de UI devolvió `EPERM`.

| Criterio | Vista principal | Inspector |
| --- | --- | --- |
| **Estructura** | | |
| Sin portada, lema, tarjetas flotantes o «Ver todos» | Sí | Sí |
| Abre en el trabajo útil | Sí, abre el informe del proyecto | Sí, muestra su resumen |
| Ubicación en la lista de fuentes y selección | Sí, por el proyecto activo | Sí, por el proyecto activo |
| Una acción principal con `--boton-pri` | Sí, para evaluar o aprobar el plan pendiente | No, el acceso al informe es secundario |
| Propiedades de la selección en el inspector | Sí, resumen y propiedades del proyecto en su inspector | Sí, resumen, conteos y tecnologías |
| Divisores de 1 px o cambios de superficie | Sí | Sí |
| Ajustes en su propia ventana | Sí, por el armazón | Sí, por el armazón |
| **Puntero y selección** | | |
| Flecha en controles y filas, mano solo en enlaces externos | Sí | Sí |
| Barras, títulos, etiquetas y botones fuera de la selección | Sí | Sí |
| Contenido útil seleccionable y copiable | Sí, con copia explícita en comandos y rutas | Sí, resumen, tecnologías y metadatos seleccionables |
| Sin rebote de ventana ni zoom con teclado o trackpad | No se pudo comprobar | No se pudo comprobar |
| Arrastre desde barra superior y semáforos libres | No se pudo comprobar | No se pudo comprobar |
| **Teclado y sistema** | | |
| Menú contextual nativo en filas y objetos | Sí, para comandos, rutas y hallazgos mediante el menú compartido | No |
| Menú nativo con acciones y sus atajos | No, el armazón ofrece búsqueda con ⌘F y navegación con ⌘K | No |
| Operación con ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar |
| Foco visible mediante `:focus-visible` | Sí | Sí |
| Atenuación efectiva al perder el foco | No se pudo comprobar | No se pudo comprobar |
| Tema del sistema, transparencia y movimiento reducido | Sí, por las preferencias y el motor compartidos | Sí, por las preferencias y el motor compartidos |
| **Velocidad percibida** | | |
| Cambio de vista sin spinner ni recarga global | Sí, carga diferida con estado en el informe | Sí, lectura localizada |
| Cambio de vista en 150 ms o menos | No se pudo comprobar. La entrada local se configura en 140 ms | No se pudo comprobar |
| Carga localizada sin bloquear el resto | Sí | Sí |
| **Trabajo agéntico y auditoría** | | |
| Decisión, trabajo en curso y VERIFIED a primera vista | No, muestra análisis y revisión del plan | No, muestra análisis y estado del plan |
| Tres estados por agente con datos reales | No, indica el agente que analiza el repositorio | No, indica el agente que analiza el repositorio |
| Ver qué se hará antes de aprobar | Sí, objetivo, pasos, criterios, archivos y pruebas | No, el contrato está en el informe completo |
| Veredicto, evidencia y salto al diff | No | No |
| Diff separa cambios relevantes y admite notas | No | No |
| Trazas largas resumidas, con detalle bajo demanda | Sí, la salida de pruebas se puede desplegar | No |
| Modelo, rama o worktree, contexto y motivo de bloqueo visibles | Sí, cuando vienen en el informe; los informes viejos pueden carecer del motivo original | No, el motivo y la rama de trabajo del informe quedan en la vista principal |
| Caché diferenciada de gasto nuevo | No | No |
| **Identidad de Quimera** | | |
| Colores mediante tokens de `app.css` | Sí | Sí |
| Rojo para selección, foco, acción o atención | Sí | Sí, por los controles y mensajes del armazón |
| Animaciones expresivas localizadas | Sí, orbe durante el análisis y movimiento en selección, expansión y copia | Sí, orbe durante el análisis |
| Texto de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí |
| **Proyecto** | | |
| Datos reales y vacíos explícitos | Sí | Sí |
| Botones funcionales | Sí | Sí |
| Español neutro de Costa Rica | Sí | Sí |
| Roles accesibles y contraste | Sí, controles semánticos y script de contraste | Sí, controles semánticos y script de contraste |
| ≤950 líneas y sin dependencias nuevas | Sí | Sí |

Las pruebas cubren el formato plano de informes guardados, incluido el patrón de comandos `npm run verify:*`, y la lectura de JSON anterior a los campos de detalle. La sesión no abrió el informe real de `mycar`. También quedan pendientes las comprobaciones de foco, gestos, apertura en el editor y tiempo percibido en macOS.
