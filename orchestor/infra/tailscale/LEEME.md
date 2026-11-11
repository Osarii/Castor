# Conexión de Weir.app con Ollama remoto mediante Tailscale

Esta guía explica cómo conectar **Weir.app** en su Mac con el servidor de inferencia **Ollama** que se ejecuta en su PC de casa utilizando la red privada y cifrada de **Tailscale**.

---

## 1. Instalar Tailscale en ambas máquinas

### En su Mac
1. Descargue e instale **Tailscale** desde la Mac App Store o mediante el paquete oficial en [tailscale.com/download](https://tailscale.com/download).
2. Inicie sesión con su cuenta (Google, GitHub, Microsoft, etc.).
3. En la barra de menús de macOS, compruebe que Tailscale esté conectado y anote el nombre del equipo o verifique la conexión en el panel de control de Tailscale.

### En su PC de casa (Windows o Linux)
1. Instale Tailscale desde [tailscale.com/download](https://tailscale.com/download).
2. Inicie sesión con la **misma cuenta** utilizada en la Mac para que ambos equipos compartan la misma red privada (Tailnet).
3. Obtenga la dirección IP de Tailscale de la PC:
   - En Windows: abra el icono de Tailscale en la bandeja del sistema y copie la dirección `100.x.y.z`.
   - En Linux: ejecute en la terminal `tailscale ip -4`.
   *(La IP siempre pertenecerá al rango privado `100.64.0.0/10`, por ejemplo `100.85.12.34`).*

---

## 2. Configurar Ollama en la PC de casa

Por defecto, Ollama solo acepta conexiones locales desde `127.0.0.1`. Configúrelo para escuchar en la IP de Tailscale. Si usa `0.0.0.0`, restrinja el puerto `11434` con una regla de cortafuegos que admita únicamente el origen `100.64.0.0/10`.

### En Windows
1. Abra el menú de inicio y busque **Editar las variables de entorno del sistema**.
2. En la pestaña *Opciones avanzadas*, haga clic en **Variables de entorno**.
3. En *Variables del sistema* (o de usuario), cree una nueva variable:
   - **Nombre:** `OLLAMA_HOST`
   - **Valor:** `100.x.y.z:11434` (la IP de Tailscale de la PC).
4. Cierre la aplicación Ollama desde la bandeja del sistema (clic derecho → *Quit Ollama*) y vuelva a iniciarla para que tome la variable.
5. **Cortafuegos de Windows:** Permita conexiones entrantes al puerto TCP `11434` solo desde `100.64.0.0/10`. No acepte una regla general para todas las redes.

### En Linux (systemd)
1. Cree un archivo de anulación para el servicio de Ollama:
   ```bash
   sudo systemctl edit ollama.service
   ```
2. Inserte las siguientes líneas:
   ```ini
   [Service]
   Environment="OLLAMA_HOST=100.x.y.z:11434"
   ```
3. Guarde y reinicie el servicio:
   ```bash
   sudo systemctl daemon-reload
   sudo systemctl restart ollama
   ```
   Sustituya `100.x.y.z` por la IP de Tailscale de la PC. Si necesita `OLLAMA_HOST=0.0.0.0:11434`, limite también el acceso al puerto con una regla de cortafuegos para el origen `100.64.0.0/10`.

---

## 3. Verificar la conexión desde la Mac

Abra la terminal en su Mac y ejecute:

```bash
curl http://100.x.y.z:11434/api/version
```
*(Reemplace `100.x.y.z` por la IP de Tailscale de su PC).*

### Respuesta esperada:
```json
{"version":"0.5.4"}
```
Si recibe un objeto JSON con la versión, la conexión de red entre la Mac y la PC está funcionando correctamente.

---

## 4. Configurar la URL en Weir.app

1. Abra **Weir.app** en su Mac.
2. En la barra lateral inferior, haga clic en **Avanzado**.
3. En la pestaña **Servicios**, localice la tarjeta **Servidor de modelos (Ollama)**.
4. En el campo **URL del servidor**, ingrese:
   ```text
   http://100.x.y.z:11434
   ```
5. Haga clic en el botón **Probar conexión**.
   - Si la conexión es exitosa, aparecerá la insignia verde **Disponible** junto con la latencia en milisegundos y la versión del servidor.
6. Haga clic en **Guardar**.
   - La configuración se guardará de forma persistente en `~/.config/weir/config.json`.
   - La tarjeta **La PC · Inferencia y Reranker** se actualizará de inmediato reflejando la disponibilidad del servidor remoto.

---

## 5. Qué hacer si falla (Diagnóstico)

### Error: «Conexión rechazada» (Connection refused)
- **Causa:** Ollama no se está ejecutando o continúa escuchando exclusivamente en `127.0.0.1`.
- **Solución:** Compruebe que `OLLAMA_HOST=100.x.y.z:11434` use la IP de Tailscale de la PC y que haya reiniciado Ollama tras fijarla.

### Error: «Tiempo de espera agotado» (Timeout)
- **Causa 1:** La PC de casa está suspendida o apagada.
  - **Solución:** Configure en la PC que no entre en suspensión automática, o active la opción *Wake-on-LAN* si su red lo soporta.
- **Causa 2:** El cortafuegos (Firewall) de la PC está descartando paquetes en el puerto 11434.
  - **Solución:** Cree una regla de entrada en el Firewall para el puerto TCP `11434` restringida a la interfaz o subred de Tailscale (`100.64.0.0/10`).

### Error: «No se pudo resolver el host» o Tailscale desconectado
- **Causa:** Una de las dos máquinas perdió la conexión a la red Tailscale o la clave de autenticación caducó (*Key expiry*).
- **Solución:**
  - Ejecute `tailscale status` en ambas máquinas para verificar que aparezcan como activas.
  - En la consola de administración de Tailscale ([login.tailscale.com/admin/machines](https://login.tailscale.com/admin/machines)), compruebe si la PC tiene la sesión vencida y, si lo desea, marque la opción *Disable key expiry* para evitar desconexiones periódicas.

### Precedencia de configuración en Weir
Si definió la variable de entorno `OLLAMA_URL` en su terminal de macOS antes de abrir la aplicación (o en un entorno de desarrollo), esta variable tiene **prioridad** sobre el valor guardado en el archivo `~/.config/weir/config.json`. En la interfaz de Weir se le indicará con una insignia si el valor actual proviene de una variable de entorno. Para que la app utilice exclusivamente el archivo guardado, asegúrese de no tener `OLLAMA_URL` fijada en su sesión de shell.


## Castor remoto y usuarios de Windows

En la PC que ejecuta Castor, obtenga su IPv4 de Tailscale con `tailscale ip -4` y arranque el servidor Go con `-escuchar 100.x.y.z:8080` (sustituya la IP por la propia). Compruebe desde otra máquina del tailnet `curl http://100.x.y.z:8080/health`. No use `0.0.0.0` sin un cortafuegos que limite el puerto TCP 8080 al origen `100.64.0.0/10`; limite igualmente 11434 para Ollama. No redirija estos puertos en el router ni los publique en internet.

Para invitar a otra persona, abra la consola de administración de Tailscale, sección **Users**, seleccione **Invite users** e invite su dirección de correo. La persona acepta la invitación e inicia sesión en Tailscale en su equipo Windows. El administrador debe comprobar que las reglas de acceso del tailnet permiten a esa identidad llegar a la PC en los puertos 8080 y 11434.

En Windows, instale Tailscale y conéctese al tailnet invitado. Instale el paquete de Weir para Windows. En **Avanzado → Servicios**, escriba `http://100.x.y.z:8080` en **Servidor de Castor** y `http://100.x.y.z:11434` en **Servidor de modelos (Ollama)**. Use **Probar conexión** y **Guardar** en cada tarjeta. La configuración queda en `config.json`; `CASTOR_URL` (o `ORCHESTOR_FIBER_CASTOR_URL`) y `OLLAMA_URL` tienen prioridad si están definidas en el entorno del proceso.

En la PC del dueño, genere una cuenta con `castor-cuentas crear <nombre>` y entregue el token por un canal privado. En Weir, escríbalo en **Avanzado → Token de Castor** y pulse **Guardar**. También puede definir `CASTOR_TOKEN` en el entorno del proceso; tiene prioridad sobre `config.json`. **Probar conexión** consulta una ruta protegida: 401 significa que Castor pide un token válido; 403 indica que la cuenta fue revocada. Para rotarlo, cree un token nuevo en la PC del dueño, actualícelo en Weir y revoque el anterior con `castor-cuentas`.
