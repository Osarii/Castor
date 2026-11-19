# Castor · PWA del empresario

Aplicación web instalable (PWA) para que el empresario grabe su problema desde el celular y publique un trabajo. Funciona sin conexión tras la primera visita y guarda las grabaciones localmente en IndexedDB (la publicación es simulada en `js/api.js`).

## Probar en local

```bash
./probar.sh
```

Abre `http://localhost:5300` en tu navegador. Los navegadores tratan `localhost` como contexto seguro, por lo que el micrófono, IndexedDB y el Service Worker funcionan sin configurar certificados.

## Probar desde un celular real (HTTPS obligatorio)

En un teléfono conectado por red local, el navegador bloquea el micrófono y el Service Worker si la dirección no usa **HTTPS**. Para probar desde un celular sin pagar ni desplegar un servidor, usa una opción gratuita de túnel HTTPS sobre el puerto `5300`:

- **Tailscale Serve** (si ya usas Tailscale en tu equipo y celular): `tailscale serve 5300` genera una URL `https://<tu-equipo>.<tu-red>.ts.net` privada con certificado válido.
- **Cloudflare Tunnel temporal**: `cloudflared tunnel --url http://localhost:5300` crea un enlace `https://*.trycloudflare.com` de prueba mientras el comando siga activo.

## Instalar en el celular

- **Android (Chrome / Edge):** abre la URL HTTPS y toca el botón **Instalar** que aparece en la parte inferior, o abre el menú del navegador (`⋮`) y elige **Instalar aplicación** / **Añadir a pantalla de inicio**.
- **iPhone (Safari):** abre la URL HTTPS en Safari, toca el botón **Compartir** (cuadro con flecha hacia arriba) y selecciona **Añadir a pantalla de inicio**.
