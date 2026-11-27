# R1 · Revisión de código y bugs

## Alcance

Revisé `git diff origin/integrado` (202 archivos) y seguí los flujos con más riesgo: cargas y autenticación móvil, navegación Android, tareas y ventanas de escritorio, suscripciones y sondeos, aislamiento Rust y migración SQL. La mayor parte del diff son cambios de nombre Castor → Quimera; concentré las correcciones en cambios de comportamiento verificables.

## Errores corregidos

- **Detalle FDE fuera de orden:** dos cargas del mismo trabajo podían resolverse en orden inverso; la más vieja sobrescribía los eventos nuevos. Cada apertura tiene ahora una generación propia. El reinicio de sesión invalida las cargas pendientes.
- **Datos de otra sesión:** `cargarDatosFde` podía terminar después de cerrar sesión y volver a poblar trabajos, avisos y dispositivos. La carga comprueba que su generación siga vigente antes de modificar el estado.
- **Creación presentada como fallida:** si el servidor creaba un trabajo pero fallaba la consulta posterior de eventos, la función devolvía `null`. La hoja podía invitar a repetir la creación y duplicar el trabajo. Ahora devuelve el trabajo creado y muestra por separado el error al cargar eventos.
- **Perfil de autenticación fuera de orden:** al cambiar de usuario, una consulta lenta del perfil anterior podía reemplazar el perfil de la sesión nueva. La hidratación invalida resultados anteriores y limpia el perfil visible mientras obtiene el actual.
- **Sesión restaurada después de cerrar o desmontar:** la consulta inicial de autenticación podía terminar tarde, restaurar un perfil y crear una suscripción tras detener la app o cerrar sesión. La inicialización ahora se invalida y no registra escuchas tardías.
- **Escucha perdida al cerrar sesión:** la invalidación de la carga inicial también podía dejar sin efecto los cambios de autenticación posteriores. La escucha se renueva al salir y vuelve a hidratar el perfil cuando se entra de nuevo.
- **Datos FDE de una cuenta anterior:** un cambio directo entre perfiles FDE mantenía montada la pantalla sin recargarla. Ahora observa el identificador del perfil, limpia los datos anteriores antes de cargar y reinicia el estado al desmontar.
- **Creación pendiente al salir:** una respuesta tardía de creación de trabajo podía volver a poblar la pantalla con datos privados después del cierre de sesión. La creación conserva su resultado, pero no modifica el estado invalidado.
- **Eventos del trabajo recién creado fuera de contexto:** si se abría otro detalle mientras llegaban los eventos de la creación, estos podían aparecer en el trabajo equivocado. La carga del detalle tiene ahora su propia generación y muestra el estado de espera.

Las pruebas nuevas cubren respuestas fuera de orden del mismo trabajo, de perfiles y de eventos del trabajo creado; cierre de sesión durante cargas de autenticación, datos y creación; cambio directo de usuario; y fallo de eventos después de crear el trabajo.

## Verificación

- `bun test src`: 288 pruebas aprobadas, 0 fallidas.
- `bun run check`: 0 errores, 0 advertencias; ningún archivo de código supera 950 líneas.
- `git diff --check`: sin errores de formato.

No modifiqué Rust; no correspondía ejecutar `cargo test --offline`. No se usaron servicios reales ni se ejecutaron migraciones. No pude verificar el comportamiento en un dispositivo Android o en una app Tauri empaquetada con esta ejecución sin interfaz.

## Pendiente y dudas

- La actualización de avisos resueltos desde otro dispositivo sigue dependiendo de reconectar; el canal actual solo escucha inserciones. Está descrito en `docs/noche/movil.md` y requiere definir la fuente de eventos autorizada.
- Confirmar si un error al cerrar sesión en el proveedor debe conservar la sesión local o forzar su cierre. El comportamiento actual la cierra localmente e informa el error; conviene fijar el contrato antes de cambiarlo.
