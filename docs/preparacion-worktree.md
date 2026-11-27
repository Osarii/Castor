# Preparación de worktrees por proyecto

En la raíz del repositorio del proyecto, agrega `castor.json` al commit base:

```json
{
  "preparacion": ["bun install --frozen-lockfile"],
  "limpieza": [],
  "timeout_segundos": 600,
  "red": true
}
```

Las listas son opcionales y admiten hasta 20 comandos cada una. El tiempo por comando va de 1 a 1800 segundos; por defecto es 600. `red` es `false` por defecto. El archivo tiene un máximo de 16 KiB y cada comando 2000 caracteres. Se rechazan campos desconocidos, comandos vacíos y caracteres de control o invisibles. Los comandos se ejecutan con `/bin/sh -c` (`cmd /C` en Windows).

Quimera lee los bytes de `castor.json` **del commit base**, no de los cambios locales. La vista del proyecto muestra los comandos, la red y el tiempo; el usuario debe aprobar ese contenido. La aprobación guarda fuera del repositorio, en el directorio de datos de Quimera, un hash de los bytes exactos. Se comparte entre worktrees del mismo repositorio y solo hay un hash vigente. Cambiar el archivo o volver a una versión anterior requiere aprobar de nuevo. Si falta la aprobación o no se puede leer con seguridad, la misión se detiene antes de invocar agentes. Sin `castor.json` en el commit base, el comportamiento existente continúa.

La preparación se ejecuta en el candidato temporal de pruebas justo después de crear el worktree y antes de copiar los cambios del agente. También se ejecuta al empezar una fase concurrente, antes de sus agentes. **Una misión no concurrente trabaja en el repositorio del usuario y no ejecuta preparación allí.** La limpieza usa el mismo plan en memoria, se intenta al terminar y nunca tiene red. Las pruebas continúan sin red.

Los comandos pasan por el aislamiento estricto del motor. Solo pueden escribir en el worktree y en un directorio temporal propio, usado para `TMPDIR` y las cachés de bun, npm y XDG. No se heredan secretos en el entorno. En macOS, antes de cada comando se corre la misma sonda de sandbox que usan las pruebas. La preparación debe dejar el archivo `.git` intacto y solo puede crear archivos ignorados por Git. La limpieza de una fase no puede cambiar lo que se va a confirmar: si lo hace, la fase queda `FAILED` (`LIMPIEZA_INTEGRIDAD`). Un fallo de limpieza sin cambios no altera el veredicto y queda en la evidencia (`limpieza_error`) o en la salida de las pruebas. La limpieza dispone de 60 segundos en total.

La vista del proyecto muestra el `castor.json` de `HEAD`, que es el commit base que se exige al lanzar. El panel no aparece si `HEAD` no trae ese archivo. La aprobación solo se puede dar desde ese panel: no hay comando de CLI, MCP ni API HTTP. En compilaciones de desarrollo con `CASTOR_UI_BRIDGE=1` se rechaza, para que un agente que maneje la interfaz no pueda aprobarse.

## Red durante la instalación

Con `red: false` (por defecto) la preparación no tiene red; una instalación que necesite descargar fallará, porque las cachés temporales empiezan vacías. Con `red: true` la preparación tiene acceso completo a la red, sin lista de dominios. **El sandbox actual no restringe la lectura: un script de dependencias podría leer archivos de tu usuario (claves SSH, tokens) y enviarlos fuera.** Revisa los comandos y los scripts que invocan antes de aprobar.

## Limitaciones

- La aprobación cubre los bytes de `castor.json`, no `package.json`, archivos de bloqueo, `Makefile` ni otros archivos que los comandos ejecuten. Si una fase anterior integrada los cambió, la preparación los usará sin pedir aprobación de nuevo.
- La limpieza de una fase corre sobre el árbol que el agente editó (sin red y con la misma confinación que las pruebas).
- Las dependencias que agregue el agente durante la misión no se instalan para las pruebas.
- Las pruebas no reciben las cachés temporales de la preparación: lo instalado debe quedar dentro del worktree.
- El sandbox limita escritura y red, no es una máquina aislada. El almacén de aprobaciones queda fuera de lo que los agentes pueden escribir con su configuración normal, pero un proceso sin sandbox de tu usuario sí podría modificarlo.
- Las misiones no concurrentes no preparan el repositorio del usuario: instala allí las dependencias que el agente necesite.
- El CLI y el modo real del MCP buscan la aprobación en su propio directorio de datos (`ORCHESTOR_DATA_DIR`); si no es el de la app, el proyecto queda sin aprobar y la misión no arranca.
- En Windows no se probó.
