# Optimización de la interfaz de Quimera

Fecha: 27 de noviembre de 2026. Alcance: `prototipo/src`, entradas HTML, configuración de Vite y CSS. No se modificó Rust, dependencias, datos guardados, contratos de comandos ni controles de seguridad.

## Resultado medido

Compilación de producción con las mismas dependencias instaladas, sin red. Tamaños exactos de los archivos emitidos, sin comprimir; `bun run build` incluye escritorio y móvil.

| Medida | Antes | Después | Diferencia |
| --- | ---: | ---: | ---: |
| JavaScript total de `dist/assets` | 923.418 B | 924.821 B | +1.403 B |
| CSS total de `dist/assets` | 308.398 B | 292.139 B | −16.259 B |
| JavaScript + CSS total | 1.231.816 B | 1.216.960 B | **−14.856 B** |
| Archivo `main-*.js` | 177.886 B | 155.663 B | −22.223 B |
| Archivo `main-*.css` | 90.634 B | 62.993 B | −27.641 B |
| Archivo `movil-*.js` | 16.070 B | 16.069 B | −1 B |
| Archivo `movil-*.css` | 6.156 B | 6.156 B | 0 B |
| Archivos dentro de `src` | 323 | 306 | −17 |
| Líneas de `.ts`, `.svelte`, `.css` en `src`, incluidas pruebas | 43.382 | 41.725 | **−1.657** |

El total de JavaScript crece 0,15 % por el control de sondeo y la separación de carga del portal; el conjunto JS + CSS disminuye 1,21 %. Los archivos `main` no representan por sí solos todas las dependencias de arranque. No se atribuyen estos bytes a una reducción equivalente de RAM.

La primera compilación normal falló porque `node_modules` era un enlace a otra copia fuera de la carpeta autorizada y Vite quería escribir `.vite-temp` allí. La medición inicial se hizo con `bun run build --configLoader runner`. Después se reemplazó únicamente ese enlace local por un directorio con enlaces a los paquetes ya instalados y cachés locales escribibles. Las compilaciones siguientes usaron `bun run build` normalmente. No se instaló, descargó ni modificó ningún paquete en la otra copia. Este ajuste local no forma parte del diff versionado.

## Código muerto retirado

Se eliminaron **20 archivos, 1.717 líneas**, incluidos sus estilos y exportaciones exclusivas:

- `src/lib/layout/ListaProyectos.svelte` y `src/lib/ui/Nav.svelte`: barra anterior, sustituida en la aplicación actual por el árbol y el riel del escritorio.
- `src/lib/modulos/hoy/Hoy.svelte`.
- `src/lib/modulos/panel/{Panel,BloqueCastor,BloqueHoy,BloqueLlamada,BloqueProxima,BloqueProyectos}.svelte`: tablero anterior y bloques privados de ese tablero.
- `src/lib/modulos/lienzo/{Flujo,Herramientas,Lienzo,MenuContexto,NodoProyecto,PanelAgente,Resumen,VistaProyecto}.svelte`, `flujo.css` y `geometria.ts`: conjunto anterior del diagrama, sin entrada desde las vistas actuales.
- `src/lib/ui/Pasos.svelte`, incluido su tipo `ItemPaso`, sin consumidores.

Comprobación antes de borrar: inventario de los archivos versionados de todo el repositorio, grafo de referencias relativas y `$lib`, y búsquedas por nombre y ruta. Se consideraron todas las entradas HTML, pruebas, scripts, `puente`, `movil-tauri`, Rust y configuraciones de plataformas; también las cadenas de importación dinámica. Las referencias ejecutables de esos conjuntos eran internas a los conjuntos eliminados. Las demás menciones correspondían a documentación histórica o coincidencias de palabras, no a importaciones ni carga por cadena. No se borraron documentos ni pruebas. Algunas referencias históricas en documentos quedan como registro de versiones anteriores.

Se quitó de `main.ts` la importación global de `@xyflow/svelte/dist/style.css`: su único consumidor era el diagrama retirado. La dependencia permanece instalada y declarada, fuera del alcance solicitado.

Se retiró el objeto SVG exportado `iconos` de `src/lib/iconos.ts`: los consumidores importaban exclusivamente `NombreIcono`; la representación real la realiza `Icono.svelte` con Lucide. Se conservaron los 43 nombres del tipo y su mapa actual, sin cambiar los iconos visibles. Este objeto ya se eliminaba del bundle por ser una dependencia de tipos: su ahorro es de código fuente, no de RAM medida.

Se conservaron `TrazaAgente`, `IconoClaude`, modelos y pruebas de orquestación: siguen utilizados por el detalle de trabajo, estado de Fiber o pruebas. También `LodgePreview`, utilizado por el arnés de pruebas de diseño.

## Duplicados y trabajo periódico

Los temporizadores de consulta repetidos se unificaron en `util/sondeo.ts` y `util/sondeo.svelte.ts`:

- Esperan a que termine la consulta antes de programar la siguiente; un servidor lento no acumula solicitudes del mismo sondeo.
- Eliminan el temporizador al ocultar el documento y vuelven a consultar al mostrarlo.
- Los consumidores del escritorio observan por contexto si su ventana está minimizada. No desmontan formularios ni pierden borradores.
- Comparten una consulta pendiente al minimizar y restaurar rápidamente el mismo componente. Limpian el listener y el temporizador al desmontarse.
- Mantienen los tratamientos de error propios de los consumidores y los límites de fallos de actividad en vivo.

Aplicado a tareas globales, avance del objetivo, mensajes en cola, claves privadas, trabajo persistente, consumo, estado de protección, reloj del navegador, vista previa/servidor/agente de Diseño, navegador de Internet, QR y concentración. El seguimiento del portal público usa el mismo planificador para visibilidad y exclusión de consultas simultáneas. Actividad en vivo conserva su cursor y registro al minimizar; solo se suspende el sondeo.

Concentración conserva el instante de finalización: minimizar no altera la duración elegida; al restaurar calcula el tiempo real transcurrido. El selector de fondo pausa también su ASCII y usa el fotograma quieto del GIF al minimizar. Se preservan cristal, animaciones de ventanas, accesibilidad, uso de IA, consumo y fondos.

El portal público deja de importarse estáticamente en `App.svelte` y se carga cuando se abre, siguiendo el patrón de los otros módulos. Los módulos grandes de proyectos y móvil ya tenían carga diferida. `jsQR` continúa separado y solo se importa cuando no existe detector nativo.

## Memoria: cambios y límites de la evidencia

- **Corregido por inspección:** `SelectorFondo` cierra el `ImageBitmap` en `finally`, también si falla la conversión del canvas. Antes el cierre normal podía saltarse al lanzar una excepción.
- **Corregido por inspección:** `DiffPrompt` cancela al desmontarse el temporizador que restablece el aviso de copia.
- **Reducido por estructura:** el historial de `ScreenshotEditor` comparte arrays de trazos confirmados e inmutables en lugar de clonar todos sus puntos en cada edición, deshacer y rehacer. Se usan estados sin proxies profundos para esos arrays. Se comprobó que el editor reemplaza las listas y `DrawingLayer` solo las lee; no se cambió el número de pasos de deshacer ni el formato guardado. No se midieron bytes de heap ahorrados.
- **Verificado con pruebas locales:** una consulta lenta no se solapa; ocultar y mostrar no la duplica; desmontar con una consulta pendiente no vuelve a programar el sondeo; un fallo permite reintentar.
- Los blobs de descarga ya tenían revocación; el transporte de Diseño elimina sus colas resueltas y la cola de entradas se destruye con la vista. Los listeners de navegación, viewport y suscripciones móviles examinados tienen limpieza. Los listeners globales de accesibilidad/fondos son inicializaciones únicas deliberadas.

**No hay una medición de RAM, CPU, arranque o fluidez de la aplicación ejecutándose.** Los efectos anteriores sobre recursos son deducciones del código y pruebas del planificador, no perfiles de WKWebView o Android. No se abrió Chromium, Electron, Playwright ni ningún servicio real.

## Verificación final

- `bun test src`: **303 pasan, 0 fallan, 66 archivos**. Antes: 300 pruebas. Las tres nuevas cubren el planificador y la exclusión de consultas.
- `bun run check`: **0 errores, 0 advertencias**. Ningún archivo de código supera 950 líneas; el más largo es `DesignMode.svelte`, 945.
- `bun run build`: correcto; comparación arriba.
- Compilación adicional móvil con `bun --bun x --no-install vite build --config vite.movil.config.ts`: correcta, sin instalación. No se empaquetó ni ejecutó Android.
- `git diff --check`: correcto.

## Pendiente, ordenado por valor

1. **Procesos Chrome huérfanos, fuera del alcance de esta copia.** El contexto proporcionado informa 816 MB en 28 procesos headless y cuatro raíces huérfanas de hasta 21 horas. Son medidas de la persona, no repetidas aquí. Pausar consultas de la UI no termina esos procesos. Revisar creación/cancelación/cierre del navegador en el motor y el puente, y verificar descendientes tras cerrar ventanas y terminar Quimera. No se tocó Rust ni se afirma resolver esa fuga.
2. **Actividad y conversaciones extensas.** Actividad en vivo acumula los pasos de la corrida; el chat carga todos los proyectos desde localStorage y vuelve a serializarlos al guardar. La presentación de actividad ya limita filas iniciales, pero eso no limita el array retenido. Recortar silenciosamente perdería historia accesible; hace falta paginación o lectura por ventanas conservando el historial y el contrato persistente. El historial de dibujo ahora comparte puntos, pero sigue reteniendo los estados de deshacer mientras está abierto.
3. **Decodificación de imágenes y cámara en hardware.** El límite existente del fondo se comprueba después de `createImageBitmap`: una imagen enorme aún puede tener un pico de memoria antes de reducirse. No se redujo la calidad ni el límite admitido. Revisar también selección de fondo que termina después de cerrar el panel y cámara/detector QR pendiente durante desmontaje, con pruebas de ciclo de vida en WebView real. La imagen de marca empaquetada sigue ocupando unos 582 kB; no se sustituyó ni recomprimió sin comprobar fidelidad.
4. **Actualizaciones que tienen efectos externos.** `fiberLanzamiento.ts` mantiene seguimiento con publicación del resultado; `estado/fiber.svelte.ts` mantiene el progreso compartido mediante contadores y generaciones. No se suspendieron ni se cambiaron sus propietarios: no son simples refrescos de presentación. Conviene separar publicación de resultados y observación visual para pausar solo esta última. Las suscripciones de avisos móviles se conservaron para no cambiar notificaciones.
5. **Paneles retenidos y llamadas entre consumidores.** Los formularios permanecen montados al minimizar para conservar su estado; se suspendió el trabajo periódico migrado. Distintos componentes todavía pueden pedir `servicioObjetivos.listar()` para necesidades propias; no se agregó una caché global con riesgo de entregar datos anteriores a una mutación. `cargarTareas` ya comparte su petición activa. Revisar una fuente única de lectura si el perfil real muestra que esas consultas dominan.
6. **Recursos dudosos y CSS global.** `logo-claro.png` sigue mencionado en `DISENO.md`; `visual.html` está documentado como maqueta separada y no es entrada de producción. Se conservaron. No se eliminaron selectores globales, tokens, nombres de iconos o exportaciones usadas solo por pruebas por simples conteos de texto: clases dinámicas, temas y consumidores de plataforma requieren evidencia adicional. Dos pequeñas rutinas de descarga parecidas permanecen separadas; unificarlas no aporta una simplificación suficiente.

No se verificaron sesiones reales, cámara/micrófono, historial interactivo de dibujo, animaciones ni reconexión de Supabase en escritorio o Android. No se usó la referencia web porque la tarea prohíbe red. Los riesgos pendientes anteriores requieren esa validación antes de atribuir un ahorro de RAM a esta tanda.
