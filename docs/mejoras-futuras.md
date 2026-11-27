# Mejoras a futuro

Ideas acordadas pero no empezadas. No bloquean el objetivo de «terminado» de `ESTADO.md`.

## Plantillas: catálogo en Supabase y búsqueda por vectores
Fase 1 (en curso): plantillas en `.zip` locales con huecos con significado (`{{empresa.nombre}}`, `{{hero.titulo}}`) que el motor de `fiber-rs` rellena con los datos del proyecto; el agente solo redacta los huecos creativos.

Fase 2 (después):
- **Catálogo en Supabase:** tabla `plantillas` (nombre, versión, descripción, huecos con su fuente) y los zips en Storage, para que sirvan al escritorio y al móvil y se añadan sin recompilar la app.
- **Búsqueda por vectores** (como los casos de errores): guardar un embedding de cada plantilla (descripción, sector, módulos, huecos) y, con los requisitos del proyecto, recomendar las 3 más parecidas con su similitud. Por debajo del umbral (hoy 0,62 en los casos) decir «no hay plantilla parecida, terreno nuevo» en vez de forzar una.
- **Dónde:** preferido Supabase con pgvector (todo en un sitio). Alternativa: reutilizar `busqueda.db` del servidor Quimera local (sqlite-vec + Ollama), pero ata las plantillas a esa máquina.
- **Para qué no usarlo:** el relleno de huecos (es determinista) ni con un catálogo pequeño (3 a 5 plantillas bastan con una lista).
- **Opcional:** indexar redacciones de huecos creativos de proyectos anteriores como ejemplos para el modelo, solo con permiso del cliente.

## Medir el ahorro de tokens
Comparar una misión con plantilla contra una similar sin ella (mismos requisitos). Hipótesis: la plantilla cubre lo común y el agente solo escribe lo específico del cliente, con menos reparaciones. Gasta cuota: pedir visto bueno antes de lanzar.
