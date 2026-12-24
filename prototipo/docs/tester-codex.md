# Probar Quimera de escritorio con datos de proyecto

El modo de prueba requiere un binario debug, `CASTOR_PRUEBA_UI=1` y `CASTOR_DATA_DIR` con la ruta de una carpeta que ya existe y está separada de los datos de Quimera. El puente se habilita aparte con `CASTOR_UI_BRIDGE=1`. La release puede seguir abierta, incluso si está ejecutando fases.

## Preparar la copia en macOS

Desde la raíz de `prototipo`, indica la ruta de una carpeta nueva cuyo directorio padre ya exista.

```sh
datos="$HOME/Documents/Quimera_noche/datos-prueba-37"
bun scripts/preparar-datos-prueba.ts "$datos"
```

El script usa `sqlite3 .backup` para `castor.db` y `rsync` para `fiber/`, `design-mode/` y `biblioteca/`. Omite los worktrees de fases, los bloqueos y los perfiles de cuentas de Codex. Ajusta los registros de importación al repo dentro de la copia y conserva el informe guardado de mycar.

La lectura de `localstorage.sqlite3` incluye el WAL de WebKit. El script guarda en `webview/localstorage.json` solo las claves de tareas, chats y recorrido. Los vínculos de los chats permiten que Fiber muestre las tareas y fases del proyecto correcto. Las claves de Supabase y los tokens quedan fuera de la copia.

## Compilar y arrancar

```sh
export CARGO_TARGET_DIR="$PWD/src-tauri/target/prueba-ui"
bun --bun tauri build --debug --no-bundle -- --features tauri/custom-protocol

CASTOR_PRUEBA_UI=1 CASTOR_DATA_DIR="$datos" CASTOR_UI_BRIDGE=1 \
  CASTOR_PRUEBA_PUERTO=8080 "$CARGO_TARGET_DIR/debug/quimera"
```

El servidor escucha en `127.0.0.1`. El puerto solicitado es 8080 por omisión. Puedes indicar otro puerto o usar 0 para que el sistema asigne uno. Si el puerto solicitado ya está en uso, el sistema asigna uno libre y el cliente de Quimera usa ese puerto automáticamente.

Tauri dirige sus datos y logs a la copia. En macOS 14 o posterior, WebKit administra un perfil persistente identificado por la ruta canónica de la copia. Tauri 2.12.6 admite `data_store_identifier` para ese perfil. En macOS, WebKit elige la ruta física del perfil y `webview/` dentro de la copia contiene los datos filtrados que se cargan al abrirlo por primera vez. Conserva la misma ruta de la copia entre ejecuciones para reutilizar el perfil. [Documentación de Tauri 2.12.6](https://docs.rs/tauri/2.12.6/tauri/webview/struct.WebviewWindowBuilder.html#method.data_store_identifier)

El escritorio abre con `prueba@quimera.local` directamente en debug con el modo de prueba activo. Usá la compilación de Tauri del ejemplo para que el frontend también se construya en modo debug. La sesión ficticia se mantiene en memoria y omite la autenticación de Supabase y GitHub. El servidor embebido usa un token nuevo en memoria, conserva el identificador de la cuenta local de la copia y cambia allí el hash del token. En modo de prueba se omiten la instancia única, la recuperación automática de objetivos y el vigilante de cuota. Fiber conserva el ejecutor `fail_closed` y las acciones de objetivos que pueden iniciar trabajo quedan deshabilitadas.

## Probar la app del iPhone contra la copia

Agregá `CASTOR_PRUEBA_TELEFONO=8791` al arrancar. La puerta del teléfono escucha solo en `127.0.0.1` con ese puerto, deja el código en `$datos/telefono-prueba.txt` y aprueba sola al simulador que lo use. Existe solo en debug y con el modo de prueba activo; las respuestas que despachan agentes y las consultas a la IA siguen apagadas.

```sh
SIMCTL_CHILD_QUIMERA_CODIGO="$(cat "$datos/telefono-prueba.txt")" xcrun simctl launch booted cr.quimera.iphone
```

Un simulador puede guardar un vínculo anterior con la Mac real: usá uno sin vincular o compilá la app con otro identificador.

## Leer el puente

Desde otra terminal define `datos` con la misma ruta. `ui-bridge.json` tiene tres campos cuando el modo de prueba está activo.

- `puerto` es el puerto del puente HTTP.
- `puerto_servidor` es el puerto efectivo del servidor de proyectos.
- `token` autentica el puente y se lee directamente del archivo privado.

```sh
datos="$HOME/Documents/Quimera_noche/datos-prueba-37"

ui() {
  bun -e '
    const [dir, accion] = process.argv.slice(1);
    const { puerto, token } = await Bun.file(dir + "/ui-bridge.json").json();
    const res = await fetch(`http://127.0.0.1:${puerto}/ui`, {
      method: "POST",
      headers: { Authorization: "Bearer " + token, "Content-Type": "application/json" },
      body: accion,
    });
    console.log(JSON.stringify(await res.json(), null, 2));
    if (!res.ok) process.exitCode = 1;
  ' "$datos" "$1"
}

bun -e 'const { puerto, puerto_servidor } = await Bun.file(process.argv[1]).json(); console.log({ puerto, puerto_servidor });' "$datos/ui-bridge.json"
ui '{"accion":"snapshot"}'
ui '{"accion":"texto"}'
```

1. Ejecutá `ui '{"accion":"texto"}'` y comprobá que aparece **Hoy** o **Todos los proyectos**.
2. En el snapshot, buscá **Todos los proyectos** y usá su referencia con `ui '{"accion":"click","ref":"eN"}'`. Sustituí `eN` por la referencia de esa lectura. En el texto de **Generador de publicidad**, comprobá **Terminado** y **Ver recorrido**. Abrí el recorrido con su referencia para revisar las fases.
3. Volvé a **Todos los proyectos**, abrí **mycar** y seleccioná **Ver informe** si estás viendo sus tareas. Comprobá que aparece **Informe de importación** con los resultados guardados. Repetí el snapshot después de cada cambio de pantalla para obtener referencias vigentes.

## Vista demo del plan vivo (solo debug)

Para inspeccionar `TarjetaPlanVivo` y `CajaPreguntaIA` en **Hoy** sin lanzar agentes reales ni tocar proyectos, añadí `QUIMERA_PLAN_VIVO_DEMO=1` al arrancar el binario debug. Esta bandera solo se compila bajo `debug_assertions` en Rust y `__QUIMERA_DEBUG__` en el frontend, por lo que no existe en las compilaciones de release.

```sh
CASTOR_PRUEBA_UI=1 CASTOR_DATA_DIR="$datos" CASTOR_UI_BRIDGE=1 \
  CASTOR_PRUEBA_PUERTO=0 QUIMERA_PLAN_VIVO_DEMO=1 \
  "$CARGO_TARGET_DIR/debug/quimera"
```

También funciona en desarrollo local con `QUIMERA_PLAN_VIVO_DEMO=1 bun --bun tauri dev`.

### Qué se debe ver en Hoy

- En el encabezado: el `<Orbe>` activo y la línea de estado para **La última vigilia · fase 7**.
- En la sección **Proyectos**: la tarjeta quieta (sin border glow) de **La última vigilia · Fase 7 · Modo historia** ocupando 2×2 en el bento, con el anillo de pasos (`2 / 4` → `3 / 4`), el bloque **Ahora**, 4 pasos (2 hechos con evidencia de `captura` y `6 pruebas`, 1 en curso con sus últimos eventos y 1 pendiente), resumen de repeticiones (`2 arranques · 1 reintento`) y 1 supuesto con botón **Revisar**.
- Avance automático cada 5 segundos: primero entra un evento nuevo (pruebas que pasan tras el reintento), luego el paso en curso termina y empieza el paso 4, y el ciclo vuelve a repetirse para revisar las transiciones y el movimiento.
- **Ver línea de tiempo técnica**: despliega `TrazaAgente` con pasos de ejemplo de la fase.
- **Caja para preguntar**: permite escribir y enviar una pregunta sin detener ningún agente; `preguntar_fase_en_curso` devuelve una respuesta fija en modo demo sin invocar a ningún proveedor externo y la muestra debajo en la tarjeta.
