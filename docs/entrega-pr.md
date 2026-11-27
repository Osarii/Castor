# Subir rama y abrir PR

En «Cambios», elige una tarea verificada. En el flujo serial, confirma primero los cambios en un commit propio e indica su SHA, o deja el campo vacío para usar HEAD. En una fase concurrente se usa siempre `commit_fase`, incluso después de integrar y borrar la rama de fase. Pulsa «Preparar PR», revisa el remoto, la rama, el commit, la rama base, todos los commits y archivos, marca la confirmación y pulsa «Subir rama y abrir PR».

Quimera exige evidencia final `VERIFIED` con auditoría `PASS`, identidad de misión y proyecto coincidente, archivos autorizados y parches iguales a los del commit. El commit debe tener un solo padre, igual a `project.base_commit`. Si la evidencia no tiene diffs, no se publica. El plan se recalcula antes de subir; la confirmación incluye URL, rama, commit y huella SHA-256. La publicación está serializada. Si el PR falla después del push, la rama queda subida y puede reintentarse sin moverla; una rama remota con otro SHA se rechaza.

Solo se admiten remotos GitHub HTTPS o SSH sin credenciales embebidas. La rama base se toma del `HEAD` remoto. Los hooks locales se muestran, pero no se ejecutan. Quimera rechaza configuración Git local o de worktree capaz de ejecutar programas o desviar destinos, ejecuta Git y `gh` con entorno controlado y tiempo límite, y no lee ni guarda tokens. HTTPS usa el credential helper de `gh`; SSH usa `BatchMode` e ignora `core.sshCommand` global.

Limitaciones: solo GitHub; los archivos de Git LFS y los submódulos pueden requerir pasos manuales porque no se ejecutan hooks. Las pruebas usan repositorios bare locales y un `gh` falso; el flujo no se ha probado contra GitHub real ni con autenticación real.

La configuración local rechazada incluye casos legítimos (por ejemplo, `core.hooksPath` de husky, cualquier `http.*` o `credential.*` local, o un clon parcial): quita o mueve esa clave a tu configuración global antes de publicar. La configuración global del usuario se considera de confianza. Cada archivo del diff debe estar dentro del alcance autorizado. El enlace del PR puede no abrirse desde la ventana de la app: cópialo. No se pasan variables de proxy a Git ni a `gh`.
