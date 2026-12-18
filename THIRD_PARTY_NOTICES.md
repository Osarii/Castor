# Componentes de terceros de la integración de protecciones

Este archivo registra los componentes incorporados o reutilizados por la integración del inicio y las protecciones. No es un inventario exhaustivo de todas las dependencias de Quimera.

## adblock-rust

- Proyecto: Brave `adblock-rust`.
- Paquete utilizado: `adblock` 0.13.6.
- Repositorio: https://github.com/brave/adblock-rust
- Paquete y código de la versión: https://crates.io/crates/adblock/0.13.6
- Código publicado: https://docs.rs/crate/adblock/0.13.6/source/
- Licencia declarada por la biblioteca: MPL-2.0.
- Texto de licencia: https://www.mozilla.org/MPL/2.0/

Quimera utiliza la biblioteca como dependencia de Cargo. Esta integración no modifica su código fuente ni incorpora los recursos de marca o la interfaz del navegador Brave. La interfaz Svelte pertenece al proyecto Quimera y usa su paleta existente.

## Lista de dominios de Steven Black

Se reutiliza la lista que ya estaba versionada en `navegador/browser-core/data/stevenblack-hosts-01.txt` a `stevenblack-hosts-04.txt`.

Su atribución y texto de licencia MIT se conservan en [stevenblack-license.txt](navegador/browser-core/data/stevenblack-license.txt). No se añaden descargas de listas ni actualizaciones automáticas en esta integración.

## RTK OSS

Quimera distribuye `rtk-oss` 1.4.0 de RTK AI Labs bajo Apache-2.0. El binario se
obtiene de la [publicación oficial v1.4.0](https://github.com/rtk-ai/rtk/releases/tag/v1.4.0)
durante el empaquetado. Se incluye una copia de la [licencia Apache-2.0](prototipo/src-tauri/resources/rtk/LICENSE)
junto al ejecutable.
