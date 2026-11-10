# Universo · lógica (pendiente, después de terminar lo visual)

Decisión del usuario (2026-11-10): primero se termina el **visual** del Universo; la **lógica** viene después.

## Orden
1. **Visual** (ahora): `prompt-codex-ui-universo-correccion.md` (capturas, verificación visual, medidas, commit) + los ajustes visuales que el usuario pida al ver la app.
2. **Lógica** (después): `prompt-codex-ui-universo-v2-crear.md`. Cuando se lance, el «Paso 0» ya estará hecho por la corrección: quitarlo del prompt.

## Qué incluye la lógica
- Clic derecho en el universo → **Crear proyecto** (nace una galaxia).
- Dentro: elegir **arrastrando** los agentes: 1 orquestador, 1 auditor, N implementadores (con alternativa por teclado).
- **Subagentes** por cada IA (satélites distintos de las lunas).
- Agregar **skills / plugins / scripts / mods** a cada IA desde ahí mismo.
- Origen: **importados por link** (https) o desde una **biblioteca** nuestra (`orchestor/biblioteca/` + carpeta del usuario).
- Seguridad: lo importado nunca se ejecuta; vista previa, origen, SHA-256 y confirmación; scripts y mods deshabilitados hasta aprobarlos.
- Persistencia en JSON versionado (escritura atómica) y «Exportar manifiesto» compatible con Fiber.
- Alcance: solo configura; no lanza agentes ni misiones; no toca `fiber/`, `server/` ni `src/`.

## Ideas para más adelante (no incluidas)
- Que Fiber ejecute las misiones con los roles configurados desde la UI.
- Habilitar scripts/mods aprobados.
