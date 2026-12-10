# Encargo 45 · Pintado durante una fase

Las cinco capturas de la release del 9 de diciembre muestran tres síntomas: tarjetas de Coordinar con una franja diagonal o sin texto, regiones grises o negras en las barras del escritorio y pérdidas parciales de la cabecera de Fases. En una captura quedan visibles el visor de diff y algunos controles dentro de la región afectada. El informe original indica que el scroll a veces recuperaba el pintado.

## Qué mostró el código

- El orbe montaba dos canvas visibles para el cruce entre estados. La copia con `drawImage` se hacía al cambiar de aspecto y la lectura de píxeles se hacía al resolver el color. El giro normal repintaba el canvas principal, con una espera mínima de 16 ms. Ahora un solo canvas dibuja los mismos puntos con un máximo de 24 cuadros por segundo y se pausa fuera de pantalla, con la ventana oculta o sin foco. La preferencia de movimiento reducido conserva un cuadro estático.
- El selector de Coordinar renderizaba un degradado cónico giratorio bajo una máscara de borde. Esa geometría encaja con la franja diagonal observada. La acción de `[data-relleno]` ya estaba desactivada y conservaba una capa sin uso. Coordinar pinta el color de estado en el borde permanente de la tarjeta. El relleno del botón y la selección de filas salen del estado CSS directamente.
- Se retiraron la promoción forzada del diff y las capas de hover de la barra lateral, el estado y las filas de actividad. El giro de carga está en íconos, `brillo` está en las piezas del esqueleto y el pulso de la traza está en su relleno. En la actividad, «En vivo» es texto y el reloj mueve el cabezal de la línea de tiempo.
- Fases consume lecturas por sondeo. La lista de fases ya tenía claves por ID y los avisos del objetivo ya se deduplicaban. Las lecturas periódicas del plan se publican juntas en el siguiente cuadro visible y conservan las referencias de las fases, avisos y políticas que siguen iguales. Los avisos de captura y diagnóstico tienen claves de texto. El inspector publica la selección y evidencia solo cuando sus valores cambian.

Estas observaciones identifican trabajo de renderizado evitable. La causa del fallo de composición de WebKit sigue sin confirmar.

## Ejecutar el modo de estrés en Mac Intel

Desde `prototipo`, con una carpeta temporal vacía y una compilación debug:

```sh
datos_prueba="$(mktemp -d /private/tmp/quimera-pintado.XXXXXX)"
TAURI_ENV_DEBUG=true bun run build
cargo build --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
CASTOR_PRUEBA_UI=1 CASTOR_ESTRES_PINTADO=1 CASTOR_DATA_DIR="$datos_prueba" \
  CASTOR_PRUEBA_PUERTO=0 ./src-tauri/target/debug/quimera
```

La prueba usa el perfil aislado y la sesión ficticia de `CASTOR_PRUEBA_UI`. Abre el proyecto de prueba en Fases con una fase terminada y otra en curso. La actividad simulada usa la lectura incremental habitual y muestra la línea de tiempo «En vivo». Se generan cuatro lecturas del plan cada 20 ms mientras la ventana está visible. Cada ráfaga conserva los avisos fijos y cambia una entrada. En release, el modo queda desactivado.

Con la fase activa, alterná entre Coordinar, Actividad y Cambios. Abrí el inspector y desplazá el contenido. Revisá las tarjetas de proyecto, los textos y el avatar de la barra lateral, las barras de título y estado, y los avisos y pestañas de Fases. Minimizá y restaurá la ventana, cambiá el foco y activá Reducir movimiento para comprobar el comportamiento de los orbes.

## Resultado de la verificación

- Se compilaron los frontends debug y release y el binario debug de escritorio. La bandera de estrés aparece solo en el bundle debug. En este Mac Intel con macOS 14.3.1, ambos arranques aislados registraron conexiones inválidas con servicios de macOS y no dejaron el archivo del puente. Se detuvo cada proceso de prueba tras 12 s. Quedó pendiente observar una sesión válida con orbes, eventos y el inspector activos y comprobar si reaparecen las bandas de la release.
- El reloj falso verificó el tope de pintado y la pausa en los tres casos. Las pruebas de código verificaron el canvas único, el CSS de las regiones, las claves de avisos y fases, y la publicación de una sola lectura por cuadro con la última versión de cada ráfaga.

| Verificación | Antes | Después |
| --- | ---: | ---: |
| `bun test src` | 1018 pasaron / 0 fallaron | 1024 pasaron / 0 fallaron |
| `bun run check` | 0 errores / 0 avisos | 0 errores / 0 avisos |
| `bun scripts/lineas.ts` | 1193 archivos / 0 sobre el límite | 1197 archivos / 0 sobre el límite |
| Fiber `cargo test --lib`, dentro del sandbox | 595 pasaron / 16 fallaron / 11 ignoradas | 595 pasaron / 16 fallaron / 11 ignoradas |
| Tauri `cargo test`, dentro del sandbox | 192 pasaron / 10 fallaron / 1 ignorada | 192 pasaron / 10 fallaron / 1 ignorada |

En Rust se repitieron los mismos fallos observados antes de los cambios, incluidas las restricciones del sandbox para sockets y aislamiento de procesos y el fallo preexistente `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`. Sigue pendiente repetir las suites fuera del sandbox. La escritura en `ESTADO.log` fue rechazada por los permisos del entorno.
