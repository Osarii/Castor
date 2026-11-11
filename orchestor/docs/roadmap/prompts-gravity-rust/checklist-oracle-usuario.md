# Lo que haces tú para desplegar Weir en Oracle (resumen de `infra/oracle/LEEME.md`)

Antes de empezar: ten a mano tu correo, una tarjeta para verificar la cuenta de Oracle (Always Free no cobra) y tu cuenta de Cloudflare con un dominio.

1. [ ] Crear la cuenta de Oracle Cloud y la VM ARM64 Ubuntu (Always Free). Guardar la llave SSH.
2. [ ] En la VM: `ufw` solo con SSH y `tailscale0` (sección 3 del LEEME). No abrir puertos web.
3. [ ] Tailscale: instalarlo en la VM y en la PC con la RTX 4060 (misma cuenta). Anotar la IP `100.x.y.z` de la PC.
4. [ ] En la PC: Ollama escuchando solo en esa IP (`OLLAMA_HOST=100.x.y.z:11434`), con el modelo bge-m3 y el de trabajo descargados. Probar desde la VM: `curl http://100.x.y.z:11434/api/version`.
5. [ ] Cloudflare: crear el Tunnel hacia `http://127.0.0.1:3000` y una aplicación de Access que permita solo tu correo.
6. [ ] En la Mac: `infra/oracle/build.sh` y luego `desplegar.sh` (copia al VPS). Poner `OLLAMA_URL`, `WEIR_AUTH_TOKEN` (`openssl rand -hex 32`) y `WEIR_ALLOWED_EMAILS` en `/etc/weir/env`.
7. [ ] Verificar: sin credencial la API responde 401; con Access y tu correo entra; Weir ve a Ollama.

Dime en qué paso estás y te acompaño con los comandos.
