---
name: user-mac-apple-silicon
description: "Mac vieja: Intel con MacPorts (/opt/local). Mac mini nueva (desde 2026-12-13): Apple Silicon; gestor de paquetes por confirmar"
metadata:
  node_type: memory
  type: user
  originSessionId: 4c6d09f3-a248-4424-af08-1556706abaa0
  modified: 2026-12-13T21:02:50.036Z
---

Hasta 2026-12-13 la Mac de Jared era Intel y usaba MacPorts (`/opt/local/bin/port`), nunca Homebrew; me corrigió cuando le sugerí Homebrew para MySQL.

Desde esa fecha trabaja en una **Mac mini con Apple Silicon**. No sé aún qué gestor de paquetes usa allí: no asumir MacPorts ni Homebrew, preguntar o mirar `/opt/local`, `/opt/homebrew` y `which port brew` antes de sugerir comandos. Rutas y binarios de la Mac vieja (Intel, `/usr/local`) pueden no existir; los binarios compilados para x86_64 no sirven tal cual.

**Why:** la nota anterior decía solo «Intel con MacPorts» y quedó vieja con la migración.
**How to apply:** si ya está confirmado el gestor, actualizar esta nota. Ver [[estado-2026-12-13-migracion-mac-mini]] y [[sin-node]].
