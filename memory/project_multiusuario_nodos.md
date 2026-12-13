---
name: project-multiusuario-nodos
description: Multiusuario de Weir: nodos de amigos con sus propias cuentas; qué está hecho (remote.rs) y qué falta
metadata:
  type: project
---

2026-11-12: el usuario quiere invitar ≥4 amigos con cuentas distintas, orquestados por 1–2 orquestadores (con relevo si uno cae). Construido en rama claude/castor-estilos (commits c82914c, 901872c, 00e4f7b, sin push): `fiber/src/remote.rs`, ejemplo `nodo_weir`, `docs/multiusuario.md`, cableado `WEIR_NODOS` en live_runner y lease de relevo. Probado solo con nodos simulados en el Mac.
**Why:** el amigo presta su PC como nodo con su sesión; ninguna credencial viaja. Nadie ve Castor.
**How to apply:** falta estado de misiones compartido y reponer el 2.º orquestador, UI de invitaciones, Windows sin probar, revisar términos de uso por proveedor. Run C repetido VERIFIED 2 veces; con ORCHESTOR_FIBER_CASTOR_TIMEOUT_MS=15000 Castor sí aportó (con 5 s por defecto dio timeout). Ver [[project_plantillas_run_c_2026_11_12]].
