My request for Codex: Sí: implementa la tarea «dejar Ollama en esta PC alcanzable solo por Tailscale» y deja el informe `informe-pc-tailscale.md` en esta misma carpeta.

## My request for Codex

Sí: implementa la tarea. Es autónoma: si el usuario no está, decide tú y registra lo decidido en el informe. Esta PC tiene una GPU RTX 4060 de 8 GB y corre Ollama. Detecta primero el sistema operativo (Windows o Linux) y usa los comandos de ese sistema. Español neutro (el usuario es de Costa Rica). No instales nada que no sea Tailscale; no cambies otros ajustes de seguridad del sistema sin decirlo en el informe.

Contexto: el usuario usa Weir.app en su Mac, en cualquier lugar, y necesita llegar al Ollama de esta PC por internet **sin abrir puertos en el router y sin exponerlo a internet**. La solución es Tailscale: la Mac y esta PC se ven por una IP privada `100.x.y.z`.

Tareas:
1. Comprueba si Tailscale está instalado y con sesión iniciada (`tailscale status`, `tailscale ip -4`). Si no está instalado, instálalo con el método oficial del sistema (Windows: `winget install Tailscale.Tailscale`; Linux: el script oficial de tailscale.com). **El inicio de sesión lo hace el usuario en el navegador: detente, pídeselo y espera.** Nunca pidas ni guardes contraseñas ni claves.
2. Anota la IP de Tailscale de esta PC (solo la IP `100.x.y.z`, que no es secreta).
3. Configura Ollama para escuchar **solo** en esa IP (`OLLAMA_HOST=<IP-tailscale>:11434`, variable de sistema/usuario en Windows o override de systemd en Linux) y reinícialo. Comprueba que arranque bien tras reiniciar la PC y que no falle si Tailscale tarda en subir (ordena el servicio después de Tailscale o añade un reintento); si no se puede garantizar el orden, usa la alternativa de escuchar en todas las interfaces **con una regla de cortafuegos que permita el puerto 11434 solo desde `100.64.0.0/10`** y bloquee lo demás.
4. Cortafuegos: que el puerto 11434 **no sea alcanzable desde la red local ni desde internet**. Compruébalo con `netstat`/`ss` (que no escuche en `0.0.0.0` sin regla) y deja la regla creada.
5. Modelos: confirma con `ollama list` que están `bge-m3` y los modelos de trabajo que use Weir; si falta alguno, dilo en el informe (no lo descargues sin avisar si pesa más de 5 GB).
6. Verifica: `curl http://<IP-tailscale>:11434/api/version` desde esta PC responde. Escribe en el informe el comando exacto que el usuario debe ejecutar desde la Mac para probar (`curl http://<IP-tailscale>:11434/api/version`) y la IP que debe poner en Weir.
7. Evita que la PC se suspenda con la tapa o el reposo mientras esté enchufada (ajuste de energía), y dilo en el informe.

El informe debe terminar con `PC: LISTA` o `PC: INCOMPLETA` y una lista de lo que el usuario aún debe hacer a mano.
