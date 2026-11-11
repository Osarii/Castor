> **Descartado:** Oracle no forma parte de la arquitectura actual. Castor y Ollama se alojan en la PC del usuario y se accede por Tailscale.

# Despliegue de Weir en Oracle Cloud Always Free (ARM64)

Esta guía describe el procedimiento paso a paso para desplegar **Weir** (con el motor Fiber y el buscador Castor) en una máquina virtual gratuita en la nube de Oracle Cloud Infrastructure (OCI), manteniendo la ejecución de modelos de inteligencia artificial (Ollama con GPU RTX 4060 de 8 GB) en la computadora personal del usuario de forma privada y segura.

---

## 1. Arquitectura y Principios de Diseño

```
+-----------------------------------------------------------------------------------+
|                                COMPUTADORA PERSONAL (CASA)                        |
|   - GPU NVIDIA RTX 4060 (8 GB VRAM)                                              |
|   - Ollama escuchando ÚNICAMENTE en la IP de Tailscale (OLLAMA_HOST=100.x.y.z)   |
|   - Sin puertos abiertos al router ni a internet                                  |
+------------------------------------------^----------------------------------------+
                                           | Red privada cifrada (Tailscale)
                                           v
+-----------------------------------------------------------------------------------+
|                        VPS ORACLE CLOUD ALWAYS FREE (ARM64)                       |
|   - Instancia Ampere A1 (4 OCPU, 24 GB RAM, Ubuntu 24.04 LTS aarch64)            |
|   - Fiber (Rust) + Castor (Go) + Weir Server (HTTP/SSE en 127.0.0.1:3000)        |
|   - Aislamiento en /var/lib/weir bajo usuario de sistema 'weir'                   |
|   - Sin puertos web abiertos al exterior en Security Lists de Oracle              |
+------------------------------------------^----------------------------------------+
                                           | Túnel seguro saliente (cloudflared)
                                           v
+-----------------------------------------------------------------------------------+
|                       CLOUDFLARE ZERO TRUST (TUNNEL + ACCESS)                     |
|   - Cifrado HTTPS automático y protección contra ataques                          |
|   - Autenticación previa obligatoria por correo (código PIN de un solo uso)       |
+------------------------------------------^----------------------------------------+
                                           | Conexión HTTPS
                                           v
+-----------------------------------------------------------------------------------+
|                            NAVEGADOR WEB (MACBOOK / CLIENTE)                      |
|   - Apertura de Weir desde cualquier ubicación mediante navegador web             |
+-----------------------------------------------------------------------------------+
```

---

## 2. Paso 1: Creación de la Cuenta y la Máquina Virtual en Oracle Cloud

1. **Crear cuenta Always Free**:
   - Registrarse en [Oracle Cloud Free Tier](https://www.oracle.com/cloud/free/).
   - Seleccionar una región cercana (por ejemplo, `us-ashburn-1`, `us-phoenix-1`, `sa-saopaulo-1` o `eu-frankfurt-1`).

2. **Crear la Instancia de Cómputo ARM**:
   - En la consola de OCI, ir a: **Menú** > **Compute** > **Instances** > **Create Instance**.
   - **Nombre**: `weir-vps`
   - **Image and shape**:
     - Sistema operativo: **Canonical Ubuntu 24.04** (o 22.04 LTS), arquitectura **aarch64**.
     - Shape: Seleccionar **Ampere** (VM.Standard.A1.Flex).
     - Asignar **4 OCPUs** y **24 GB de memoria RAM** (estos valores están 100 % incluidos en la capa Always Free de Oracle).
   - **Networking**:
     - Dejar la VCN y la subred pública por defecto.
     - Asignar una dirección IPv4 pública.
   - **Add SSH keys**:
     - Generar o subir la clave pública SSH de su Mac (`~/.ssh/id_ed25519.pub`).
   - **Boot volume**:
     - Configurar el tamaño del disco en **100 GB** o **200 GB** (hasta 200 GB es gratuito).
   - Hacer clic en **Create**.

3. **Conexión inicial por SSH desde su Mac**:
   ```bash
   ssh -i ~/.ssh/id_ed25519 ubuntu@<IP_PUBLICA_DEL_VPS>
   ```

---

## 3. Paso 2: Seguridad y Cortafuegos del VPS

Por diseño, **ningún puerto de Weir debe abrirse directamente a internet**:
- En las **Security Lists** de la VCN de Oracle Cloud, mantenga abiertos únicamente:
  - Puerto `22/TCP` (SSH) o restrínjalo a su IP si dispone de IP fija.
- Active el cortafuegos interno `ufw` en Ubuntu:
  ```bash
  sudo ufw default deny incoming
  sudo ufw default allow outgoing
  sudo ufw allow 22/tcp comment 'SSH'
  sudo ufw allow in on tailscale0 comment 'Trafico interno Tailscale'
  sudo ufw enable
  ```

---

## 4. Paso 3: Configuración de la Red Privada con Tailscale

Tailscale permite que el servidor en Oracle Cloud y su computadora personal se comuniquen como si estuvieran en la misma red local mediante cifrado WireGuard, sin abrir puertos en el router de su hogar.

1. **Instalar Tailscale en el VPS (Oracle Cloud)**:
   ```bash
   curl -fsSL https://tailscale.com/install.sh | sh
   sudo tailscale up
   ```
   Haga clic en el enlace generado para autenticar el VPS en su cuenta de Tailscale.

2. **Instalar Tailscale en su computadora personal (donde corre Ollama)**:
   - Descargue e instale Tailscale desde [tailscale.com](https://tailscale.com/download) en Windows o Linux.
   - Inicie sesión con la **misma cuenta** utilizada en el VPS.

3. **Identificar las direcciones IP de Tailscale**:
   - En la consola de Tailscale (o ejecutando `tailscale ip -4` en cada equipo), identifique la IP privada asignada a cada máquina (del rango `100.x.y.z`).
   - Tomemos como ejemplo:
     - PC con GPU: `100.64.0.10`
     - VPS Oracle: `100.64.0.20`

---

## 5. Paso 4: Configuración de Ollama en su Computadora Personal

Para que Ollama sea accesible exclusivamente desde el VPS mediante Tailscale y **no quede expuesto a internet**:

### En Windows:
1. Abra **Configuración** > **Sistema** > **Información** > **Configuración avanzada del sistema** > **Variables de entorno**.
2. En *Variables del sistema*, haga clic en **Nueva**:
   - Nombre de la variable: `OLLAMA_HOST`
   - Valor de la variable: `100.64.0.10:11434` (reemplace con la IP de Tailscale de su PC).
   *(Alternativamente, puede usar `0.0.0.0:11434` siempre que el Firewall de Windows mantenga cerrado el puerto 11434 en redes públicas/domésticas y solo lo permita en la interfaz Tailscale).*
3. Cierre completamente Ollama desde la barra de tareas y vuelva a iniciarlo.

### En Linux:
1. Edite la configuración del servicio:
   ```bash
   sudo systemctl edit ollama.service
   ```
2. Añada:
   ```ini
   [Service]
   Environment="OLLAMA_HOST=100.64.0.10:11434"
   ```
3. Reinicie el servicio:
   ```bash
   sudo systemctl daemon-reload && sudo systemctl restart ollama
   ```

### Verificación desde el VPS:
Desde la terminal del VPS en Oracle Cloud, compruebe que Ollama responde:
```bash
curl http://100.64.0.10:11434/api/version
# Debe responder: {"version":"..."}
```

---

## 6. Paso 5: Cloudflare Tunnel y Cloudflare Access (Acceso Web Seguro con HTTPS)

Cloudflare Tunnel crea una conexión cifrada saliente desde el VPS hacia la red global de Cloudflare. Cloudflare Access añade una capa de autenticación previa por correo electrónico, todo de forma gratuita.

1. **Instalar `cloudflared` en el VPS**:
   ```bash
   curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg | sudo tee /usr/share/keyrings/cloudflare-main.gpg >/dev/null
   echo "deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared noble main" | sudo tee /etc/apt/sources.list.d/cloudflared.list
   sudo apt update && sudo apt install -y cloudflared
   ```

2. **Crear y vincular el túnel**:
   - Inicie sesión en Cloudflare:
     ```bash
     cloudflared tunnel login
     ```
   - Cree el túnel:
     ```bash
     cloudflared tunnel create weir-tunnel
     ```
   - Asocie un subdominio propio (por ejemplo `weir.su-dominio.com`):
     ```bash
     cloudflared tunnel route dns weir-tunnel weir.su-dominio.com
     ```
   - Configure el archivo `~/.cloudflared/config.yml`:
     ```yaml
     tunnel: <ID_DEL_TUNEL>
     credentials-file: /home/ubuntu/.cloudflared/<ID_DEL_TUNEL>.json

     ingress:
       - hostname: weir.su-dominio.com
         service: http://127.0.0.1:3000
       - service: http_status:404
     ```
   - Instale y ejecute el servicio del túnel:
     ```bash
     sudo cloudflared service install
     sudo systemctl start cloudflared
     ```

3. **Configurar Cloudflare Access (Zero Trust)**:
   - Inicie sesión en el panel de [Cloudflare Zero Trust](https://one.dash.cloudflare.com/).
   - Vaya a: **Access** > **Applications** > **Add an application** > **Self-hosted**.
   - **Application name**: `Weir Mission Control`
   - **Application domain**: `weir.su-dominio.com`
   - En **Policies**:
     - Action: **Allow**
     - Rule name: `Solo mi correo`
     - Include: **Emails** > Ingrese su dirección de correo personal.
   - En **Settings**:
     - Active la opción de enviar cabeceras de usuario (`Cf-Access-Authenticated-User-Email`).

---

## 7. Paso 6: Compilación y Despliegue en el VPS

1. **Clonar el repositorio en el VPS**:
   ```bash
   cd ~
   git clone <URL_DEL_REPOSITORIO_WEIR> weir-repo
   cd weir-repo/orchestor
   ```

2. **Compilar nativamente en ARM64**:
   ```bash
   ./infra/oracle/build.sh
   ```
   *(Este script compila `weir-server` y `fiber` con Rust en modo release, compila Castor si el código está disponible, y empaqueta la interfaz en `target/oracle-release/`).*

3. **Desplegar e instalar los servicios systemd**:
   ```bash
   sudo ./infra/oracle/desplegar.sh
   ```

4. **Configurar las variables de producción**:
   Edite `/etc/weir/env`:
   ```bash
   sudo nano /etc/weir/env
   ```
   Asegúrese de establecer:
   ```ini
   WEIR_LISTEN=127.0.0.1:3000
   WEIR_AUTH_TOKEN=un_token_largo_y_seguro_generado_con_openssl
   OLLAMA_URL=http://100.64.0.10:11434
   CASTOR_OLLAMA=http://100.64.0.10:11434
   WEIR_ALLOWED_EMAILS=su-correo@ejemplo.com
   ```
   Reinicie los servicios:
   ```bash
   sudo systemctl restart castor.service weir-server.service
   ```

5. **Comprobar el estado**:
   ```bash
   sudo systemctl status weir-server.service
   curl -s http://127.0.0.1:3000/api/health
   ```

---

## 8. Paso 7: Espacio de Trabajo y Aislamiento en el Servidor

Para garantizar que los agentes de inteligencia artificial no interfieran con el sistema operativo:
- **Directorio raíz del servicio**: `/var/lib/weir`
- **Worktrees y proyectos activos**: `/var/lib/weir/live-projects`
- **Evidencias inmutables de misiones**: `/var/lib/weir/evidence`
- **Base de datos de Castor**: `/var/lib/weir/castor-busqueda.db`
- **Aislamiento en systemd**:
  - `User=weir`, `Group=weir` (usuario sin shell interactivo `/usr/sbin/nologin`).
  - `ProtectSystem=strict`: todo el sistema de archivos es de solo lectura, excepto `/var/lib/weir` y `/var/log/weir`.
  - `ProtectHome=true`: los procesos no pueden leer ni escribir en `/home/ubuntu` ni en ningún directorio de usuario.
  - `NoNewPrivileges=true`: se impide la elevación de privilegios mediante `setuid`.
  - `PrivateTmp=true`: directorio `/tmp` aislado e inaccesible para otros procesos.

---

## 9. Lista de Verificación del Día Anterior a la Presentación

Realice las siguientes comprobaciones el día previo a su presentación, **desde fuera de la red local de su hogar** (por ejemplo, conectando su Mac a la red de datos móviles 4G/5G de su teléfono):

- [ ] **1. Desactivación de suspensión en la PC de casa**:
  - En la computadora con la GPU RTX 4060, verifique que la suspensión y el modo de ahorro de energía estén desactivados ("Nunca suspender el equipo").
- [ ] **2. Conectividad Tailscale activa**:
  - Desde su teléfono o desde el VPS, compruebe que la PC aparece como *Online* en el panel de Tailscale.
  - En el VPS: `curl --max-time 3 http://100.64.0.10:11434/api/version`.
- [ ] **3. Prueba de acceso web desde red externa**:
  - Con el Mac conectado a la red móvil (o red distinta a la de casa), abra en el navegador:
    `https://weir.su-dominio.com`
  - Compruebe que Cloudflare Access solicita su correo electrónico y recibe el código de acceso de 6 dígitos.
- [ ] **4. Interfaz de Weir operativa**:
  - Tras ingresar el código, compruebe que carga la interfaz web de Weir.
  - Verifique en la sección superior o de estado que los servicios reportan:
    - Motor: `ok`
    - Castor: `ok` (o degradado si no tiene casos cargados)
    - PC / Ollama: `accesible` y con latencia medida.
- [ ] **5. Ejecución de una misión de prueba**:
  - Cree una misión de prueba rápida (o ejecute un manifiesto de prueba) para confirmar que el planificador y la orquestación completan el ciclo y la terminal de solo lectura muestra los registros correctamente.
- [ ] **6. Autenticación reforzada**:
  - Abra una ventana de incógnito en el navegador e intente acceder a `https://weir.su-dominio.com/api/crear_mision` mediante una petición directa sin autenticación; debe devolver error `401 Unauthorized`.

## Autenticación del servidor

La interfaz web solicita el token después de recibir un 401. `POST /api/login` instala una cookie `weir_auth` con `HttpOnly` y `SameSite=Strict`; se añade `Secure` cuando `X-Forwarded-Proto` es `https`. También se acepta `Authorization: Bearer`. El parámetro `?token=` no autentica. El acceso limita cada origen a cinco intentos de login por minuto.

Si no se define `WEIR_AUTH_TOKEN`, el servidor genera un token inicial y lo guarda en `/var/lib/weir/token-inicial` con permisos `600`; nunca lo imprime en el journal. El despliegue habitual genera el token en `/etc/weir/env`, accesible para root y el grupo weir, sin imprimirlo.

`Cf-Access-Authenticated-User-Email` solo es fiable si el servidor escucha en loopback detrás de cloudflared. Con `WEIR_ALLOWED_EMAILS` configurado, el servidor rechaza el arranque cuando `WEIR_LISTEN` no es loopback.
