# Cuentas de Codex: contrato Rust / Tauri

El soporte multiagente se documenta en [cuentas-agentes.md](cuentas-agentes.md),
que incluye Claude Code y Gravity además de Codex.

Quimera permite seleccionar manualmente una cuenta de Codex por objetivo. No rota
cuentas ni lanza misiones al crear, elegir o comprobar una cuenta.

## Almacenamiento

`data_dir` sigue la resolución existente: `ORCHESTOR_DATA_DIR`, después
`CASTOR_DATA_DIR`, después `<app_data_dir>/fiber`.

- Cada cuenta creada usa `<data_dir>/cuentas-codex/<id>/` como `CODEX_HOME`.
- `<data_dir>/cuentas_codex.json` contiene un array de `{id, nombre, creada}`;
  `creada` es una fecha UTC RFC 3339.
- `<data_dir>/cuentas_codex_elegida.json` contiene el ID elegido como string JSON,
  o `null` si no hay elección. Si no existe, tampoco hay elección.
- Siempre existe la cuenta virtual `predeterminada`, con nombre `Predeterminada`
  y ruta `$HOME/.codex` (`USERPROFILE` si falta `HOME`). No necesita que la carpeta
  exista y no se puede eliminar. No se incluye en el array de metadatos.

El ID se obtiene del nombre recortado: minúsculas ASCII y grupos de espacios
convertidos en un guion. Debe tener entre 1 y 32 caracteres `[a-z0-9-]`, sin
guiones en los extremos. Los nombres que producen un ID inválido, duplicado o
reservado devuelven error en español; no se añaden sufijos ni se truncan IDs.
Ejemplo: `Trabajo 2` produce `trabajo-2`. Las carpetas nuevas tienen permisos
`0700` en Unix. No se copia configuración ni autenticación de otras cuentas.

## Comandos Tauri

La UI utiliza los nombres exactos siguientes. Los argumentos Tauri de varias
palabras se envían en camelCase (por ejemplo, `cuentaCodex`).

```ts
type EstadoCuenta = { sesion_iniciada: boolean; detalle: string };
type CuentaCodex = EstadoCuenta & {
  id: string;
  nombre: string;
  ruta: string;
  predeterminada: boolean;
  elegida: boolean;
};
```

| Comando | Argumentos | Resultado |
| --- | --- | --- |
| `cuentas_codex_listar` | ninguno | `CuentaCodex[]`, predeterminada primero |
| `cuentas_codex_crear` | `{nombre: string}` | `CuentaCodex` |
| `cuentas_codex_iniciar_sesion` | `{id: string}` | `()` |
| `cuentas_codex_estado` | `{id: string}` | `EstadoCuenta` |
| `cuentas_codex_eliminar` | `{id: string}` | `()` |
| `cuentas_codex_elegir` | `{id: string}` | `()` |

Los errores rechazan la invocación con un string. `elegida` indica una elección
persistida explícita; si no existe, todas las filas tienen `false` y se conserva
el fallback de entorno. Elegir `predeterminada` fija explícitamente `~/.codex`,
incluso si existe `ORCHESTOR_MISSION_CODEX_HOME`.

Comprobar/listar ejecuta exclusivamente `codex login status`, con el `CODEX_HOME`
correspondiente y un límite de cinco segundos por cuenta. El binario se resuelve
con la lógica existente, incluida `ORCHESTOR_CODEX_BIN`. Los detalles son mensajes
fijos: sesión iniciada, sin sesión, Codex no instalado o comprobación fallida.
Nunca se devuelve stdout/stderr ni se lee `auth.json` desde Quimera.

Iniciar sesión abre una ventana nueva de Terminal en macOS mediante `osascript`,
o de `cmd` en Windows mediante `cmd /c start`, y vuelve inmediatamente tras lanzar
el proceso. Allí se ejecuta `codex login` con la ruta de la cuenta; el operador
completa el inicio y vuelve a comprobar el estado. Un éxito del comando significa
que se lanzó el proceso de apertura, no que ya se haya iniciado sesión. macOS
puede solicitar permiso del sistema para controlar Terminal. En otras plataformas
se devuelve un error de plataforma no soportada.

## Objetivos y prioridad

Para `objetivos`, acciones `crear` / `previsualizar`, el campo opcional va dentro de
`datos` y conserva snake_case:

```ts
invoke('objetivos', {
  accion: 'crear',
  datos: { ...entradaObjetivo, cuenta_codex: 'trabajo-2' }
});
```

`crear_objetivo_por_fases` acepta `cuentaCodex?: string` como argumento Tauri,
o `cuenta_codex` dentro de `plantilla`; el argumento superior tiene prioridad.

Al crear, se valida la cuenta explícita; si no se indicó, se guarda la elegida.
El objetivo persistido y las respuestas de creación/listado incluyen
`cuenta_codex`. Esa elección se conserva al reiniciar y al reintentar la misma
`solicitud_id`, aunque después cambie la cuenta elegida. La firma de idempotencia
incluye la cuenta solicitada, no la elección global resuelta después.

Para las invocaciones, la prioridad es:

1. Cuenta guardada en el objetivo.
2. Cuenta elegida en Quimera, cuando el objetivo no tiene cuenta guardada.
3. `ORCHESTOR_MISSION_CODEX_HOME` o `~/.codex`, como antes.

La ruta resuelta se entrega a `ConfigAgentes.codex_home`, que construye el entorno
`CODEX_HOME` y sus permisos de escritura. Afecta a cualquier rol de ese objetivo
que utilice Codex, incluidos supervisor y auditor. El contexto interno de despacho
usa `CASTOR_CUENTA_CODEX`; la UI debe usar los parámetros del contrato anterior.

Eliminar la elegida limpia la selección global. Eliminar una cuenta usada por un
objetivo existente hace que ese objetivo falle con un error claro al intentar
reanudar: no se sustituye silenciosamente por otra cuenta. Las rutas se validan
contra traversal y se canonizan; se rechazan enlaces de la raíz o de la cuenta.
La eliminación solo admite directorios hijos directos de `cuentas-codex`.

## Verificación sin cuota

```sh
rtk cargo test --manifest-path prototipo/fiber-rs/Cargo.toml
rtk cargo test --manifest-path prototipo/src-tauri/Cargo.toml
```

Las pruebas nuevas usan directorios temporales y un ejecutable falso. Cubren el
almacén, traversal/enlaces, predeterminada intocable, selección persistida,
prioridad/fallback, permisos de la solicitud Codex, estado sin salida sensible e
idempotencia de objetivos. La prueba de apertura solo construye el comando: no
abre Terminal ni inicia sesión. No se ejecutan misiones reales.
