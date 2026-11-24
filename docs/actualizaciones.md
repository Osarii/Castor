# Actualizaciones de Castor

El workflow `.github/workflows/lanzamiento.yml` compila y firma Windows x64,
macOS Apple Silicon y macOS Intel. Publica en `Osarii/releases` únicamente
cuando terminan las tres compilaciones. No modificar releases publicados.

Antes de lanzar, validar desde `prototipo`: `bun test`,
`bun --bun svelte-check --tsconfig ./tsconfig.json`, `bun run lineas`,
`bun run build` y `cargo test --locked --manifest-path fiber-rs/Cargo.toml`.
Consultar la versión publicada en
`https://github.com/Osarii/releases/releases/latest/download/latest.json`
y elegir la siguiente versión `0.1.N`. El dueño debe autorizar la publicación.

Con acceso a la API de GitHub:

```bash
gh workflow run lanzamiento.yml -R Osarii/Castor --ref RAMA -f version=0.1.N
```

Si la API está bloqueada pero el acceso Git funciona, el mismo workflow puede
activarse con una etiqueta nueva, después de subir y validar los cambios:

```bash
git tag v0.1.N
git push origin v0.1.N
```

No usar ambos métodos para la misma versión, ni borrar o mover una etiqueta
ya subida. El workflow obtiene la versión del parámetro manual o de la etiqueta;
no es necesario editar las versiones de la aplicación a mano.

Comprobar que el manifiesto público tiene la versión esperada, firmas y entradas
para `windows-x86_64`, `darwin-aarch64` y `darwin-x86_64`. Un push de la etiqueta
solo solicita el lanzamiento: no demuestra que la compilación o publicación
haya terminado. Los secretos de firma y publicación permanecen en GitHub Actions.

Los estilos de Escucha se mantienen en archivos CSS junto a sus componentes.
El preprocesador de `prototipo/svelte.config.js` carga esos archivos mediante
`<style src="./Componente.css">`, registra sus dependencias para desarrollo y
conserva el aislamiento CSS de Svelte.

## Validación de publicación

El último trabajo busca el borrador autenticado por versión y verifica que
`latest.json` corresponda a ella, que existan las tres plataformas, que cada
entrada incluya una firma y que sus instaladores estén cargados en ese release.
La verificación criptográfica de cada firma la realiza el actualizador al instalar.
La configuración Tauri activa `bundle.createUpdaterArtifacts` para generar los
archivos de actualización firmados. Las pruebas de esta lógica se ejecutan con
`node --test .github/scripts/publicar-release.test.cjs`.

Para aplicar cambios al workflow hay que iniciar una ejecución nueva desde el
commit corregido. Reintentar una ejecución antigua utiliza su código anterior.
No mover la etiqueta `v0.1.8` ni modificar un release ya publicado. Si la versión
sigue como borrador, se puede iniciar manualmente el workflow corregido con esa
versión para regenerar sus archivos; si ya está publicada, elegir la siguiente.
