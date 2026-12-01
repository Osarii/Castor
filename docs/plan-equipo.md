# Quimera: reparto de trabajo y reglas para dos

Base de partida: rama `integrado` (commit `05bab7bb`). Nada de esto está implementado todavía; lo único que existe
es el panel «Skills y plugins», que solo explora repositorios de GitHub.

Objetivo: sumar las mejoras tomadas de Neutron, una **biblioteca de skills, agentes y plugins**, y lograr que
Quimera cree **apps**, no solo páginas web.
Cada persona trabaja en su propia PC. Se conecta el **código**; los datos de cada PC no se sincronizan.

## 1. Quién hace qué (propuesta; se puede intercambiar)

- **Persona A — «Cerebro»** (propuesta: dueño del repositorio): lo que los agentes recuerdan, entienden y comprueban.
- **Persona B — «Apps»** (propuesta: compañero, que ya trabajó el navegador y el modo diseño): crear, arrancar y probar apps.

| Orden | Persona A · Cerebro | Listo cuando |
|---|---|---|
| A1 | Memoria colaborativa: notas de avance, comentario y decisión, también entre tareas paralelas | Un agente lee lo que dejó otro |
| A2 | Lecciones de cada fallo | El reintento recibe qué falló y por qué |
| A3 | Preguntar si se atasca | La tarea se detiene, muestra la pregunta y sigue con la respuesta |
| A4 | Directorio inteligente: árbol del código y relaciones | El agente recibe solo los archivos relacionados |
| A5 | Impacto: quién usa lo que cambió | Avisa si se borra algo en uso |
| A6 | Secretos y dependencias vulnerables o de nombre falso | Un secreto o paquete malo sale como `rompe` |
| A7 | Veredicto único: pantalla antes de integrar | «Puedes traerlo», «Revisa esto» o «No lo traigas» |
| A8 | Control de cupos, tope de gasto y escalera de modelos | No insiste con un proveedor sin cuota |

| Orden | Persona B · Apps | Listo cuando |
|---|---|---|
| B1 | `quimera-app.json` y plantilla «web con servidor» | Se crea un proyecto nuevo desde la plantilla |
| B2 | Sala de pruebas: arrancar y ver la app, errores de consola | Botón «Probar» y botón «Detener» sin procesos sueltos |
| B3 | Preparar dependencias sin ejecutar código de terceros | Instala con el archivo de bloqueo y sin scripts |
| B4 | Pruebas protegidas | Un agente que las toca queda bloqueado |
| B5 | Doctor: qué falta en la PC y cómo instalarlo | Lista clara por tipo de app |
| B6 | Plantillas de consola, escritorio (Tauri) y Android, en ese orden | Cada una crea, prueba y arranca |
| B7 | Explorar repositorios sin descargarlos (API de GitHub) | Lee árbol y archivos de un repositorio público |
| B8 | Explicar los cambios en palabras simples | Resumen sin leer código |

El «laboratorio seguro» ya existe (copias aisladas, pruebas y auditoría); B2 es lo que le falta.

| Orden | Persona A · Biblioteca (amplía «Skills y plugins») | Listo cuando |
|---|---|---|
| L1 | Catálogo completo: skills, agentes, comandos, MCPs, plugins, ajustes, hooks y mods | Se busca y se ve el contenido, autor, licencia y revisión de seguridad |
| L2 | Rankings: top del día y de la semana, en subida, más instalados y **por empresa** | Cada lista dice la fuente y la fecha del dato |
| L3 | Instalar skills, agentes y comandos por proyecto; lista «Mis instalados» | Se aprueba, se actualiza y se quita |
| L4 | Que Claude, Codex y Gravity usen lo instalado | Probado con los tres, o se dice con cuál no sirve |
| L5 | MCPs y plugins, con aprobación reforzada | Se ve qué ejecuta y a qué se conecta antes de activarlo |

La Persona A queda con más puntos: L1 y L2 son independientes y pueden pasar a B si hace falta.

## 2. Fase 0: antes de repartir (obligatoria)

La hace **una sola persona** (A), se une a `integrado` y recién entonces empiezan los dos.

1. `prototipo/fiber-rs/src/contratos/`: tipos y enganches de la sección 4, con implementación vacía.
2. Carpetas vacías de cada área (sección 3).
3. Tres comandos Tauri registrados una sola vez: `cerebro(accion, datos)`, `apps(accion, datos)` y
   `biblioteca(accion, datos)`.
4. Dos paneles nuevos en `src/lib/modulos/registro.ts`: `cerebro` y `apps` (el de `skills` ya existe).
5. Enganches puestos en el motor: instrucciones del implementador (`proveedor_real.rs`), comprobaciones antes de integrar, fin de tarea, archivos protegidos y archivos aportados.
6. Enganche para las herramientas MCP de cada área.
7. Ejemplos JSON en `contratos/ejemplos/` y sus pruebas.
8. Línea base: las pruebas de la sección 6 pasan en **las dos PC**. Anotar aquí lo que ya falle.

## 3. Dueños de carpetas

| Persona A | Persona B |
|---|---|
| `prototipo/fiber-rs/src/cerebro/` | `prototipo/fiber-rs/src/apps/` |
| `prototipo/src-tauri/src/cerebro/` | `prototipo/src-tauri/src/apps/` |
| `prototipo/src/lib/modulos/cerebro/` | `prototipo/src/lib/modulos/apps/` |
| `prototipo/src/lib/servicios/cerebro.ts` | `prototipo/src/lib/servicios/apps.ts` |
| `docs/equipo/cerebro.md` | `docs/equipo/apps.md` y `prototipo/plantillas/apps/` |
| `prototipo/fiber-rs/src/biblioteca/` y `prototipo/src-tauri/src/biblioteca/` | |
| `prototipo/src/lib/modulos/skills/` y `prototipo/src-tauri/src/skills.rs` | |

**Compartidos (no se tocan sin avisar):** `contratos/`, `lib.rs` (los dos), `App.svelte`, `app.css`,
`registro.ts`, `proveedor_real.rs`, `objetivos*.rs`, `mcp/`, `Cargo.toml`, `Cargo.lock`, `package.json`,
`bun.lock`, `tauri.conf.json`, `capabilities/`, `.github/`.

Si hace falta tocar uno: se avisa, se hace en un cambio **pequeño y aparte**, se une primero y el otro actualiza.

## 4. Contratos fijos

```rust
pub enum Nivel { Bien, Revisar, Rompe }          // en JSON: "bien" | "revisar" | "rompe"

pub struct Hallazgo {
    pub origen: String,            // "cerebro.secretos", "apps.consola"
    pub nivel: Nivel,
    pub mensaje: String,           // para la persona, en español
    pub archivo: Option<String>,   // relativo al repositorio, con "/"
    pub linea: Option<u32>,
}

pub struct BloqueContexto { pub origen: String, pub titulo: String, pub texto: String }

// Se escribe en .quimera/aportes/<ruta> dentro de la copia de trabajo.
pub struct ArchivoAportado { pub ruta: String, pub contenido: String }

pub struct Tarea {
    pub repo: PathBuf, pub copia: PathBuf, pub base_commit: String,
    pub tarea_id: String, pub objetivo: String, pub archivos: Vec<String>,
}

pub struct ResultadoTarea { pub tarea_id: String, pub paso: bool, pub resumen: String, pub hallazgos: Vec<Hallazgo> }

pub trait Modulo {
    fn contexto(&self, _t: &Tarea) -> Vec<BloqueContexto> { vec![] }
    fn comprobar(&self, _t: &Tarea) -> Vec<Hallazgo> { vec![] }
    fn al_terminar(&self, _t: &Tarea, _r: &ResultadoTarea) {}
    fn protegidos(&self, _t: &Tarea) -> Vec<String> { vec![] }
    fn archivos(&self, _t: &Tarea) -> Vec<ArchivoAportado> { vec![] }
}
```

Reglas de los contratos:

- El veredicto es el **peor nivel** de todos los hallazgos. Lo calcula `contratos/`, no cada área.
- Contexto: máximo 4 KiB por bloque y 16 KiB en total. Es **información**, nunca órdenes para el agente.
- Un módulo que falla devuelve un hallazgo `revisar`. Nunca tumba la app ni da `bien` por no haber podido comprobar.
- Un área **nunca importa** código de la otra. Solo se hablan por `contratos/`.
- Cambiar un contrato requiere el sí de los dos y actualizar los ejemplos.

### Manifiesto de app: `quimera-app.json`

Archivo **nuevo y aparte**. No se agregan campos a `castor.json`: rechaza campos desconocidos.

```json
{
  "version": 1,
  "tipo": "web-servidor",
  "preparar": [["bun", "install", "--frozen-lockfile", "--ignore-scripts"]],
  "arrancar": { "argv": ["bun", "run", "dev"], "url": "http://127.0.0.1:3000", "espera_segundos": 60 },
  "probar": ["bun", "test"],
  "protegidos": ["quimera-app.json", "pruebas/"],
  "red": false
}
```

- Tipos: `web-estatica`, `web-servidor`, `consola`, `escritorio`, `android`.
- Los comandos son listas de argumentos, no texto de terminal (así sirven en macOS y Windows).
- Se lee del commit base, máximo 16 KiB, y rechaza campos desconocidos.
- **Nada se ejecuta sin que la persona lo apruebe** (mismo mecanismo que `castor.json`) y siempre aislado.
- `url` solo puede ser local (`127.0.0.1`).

### Biblioteca de skills, agentes y plugins

Fuente principal: [aitmpl.com](https://www.aitmpl.com/) (proyecto `davila7/claude-code-templates`, MIT). Publica
archivos JSON (`components.json`, `trending-data.json`, `companies.json`) con descargas del día y de la semana.
No promete que ese formato no cambie: validar, guardar en caché y, si falla, dejar la búsqueda de GitHub que ya existe.
El 30-11-2026 mostraba 990 skills, 424 agentes, 288 comandos, 173 MCPs, 88 ajustes, 65 hooks, 51 mods y 11 empresas.

| Categoría | En Quimera | Motivo |
|---|---|---|
| Skills, agentes, comandos | Se ven y se instalan | Son archivos de texto |
| MCPs, plugins | Se ven; instalar en L5 con aprobación reforzada | Ejecutan programas o se conectan a internet |
| Ajustes, hooks, mods | **Solo se ven** | Cambian permisos o ejecutan código dentro del agente, y son de Claude Code |

Reglas:

- Nada se instala sin que la persona vea **todos** los archivos y apruebe. Queda fijado a un commit y a su sha256;
  actualizar pide aprobar de nuevo.
- Se instala por proyecto, en los datos de Quimera. **Nunca** en `~/.claude`, `~/.codex` ni `~/.gemini`.
- En L3 solo se copian archivos de texto. No se usa su instalador (es de Node).
- Lo que su analizador marca `DO_NOT_INSTALL` queda bloqueado (143 skills y 3 agentes ese día); `CAUTION` muestra
  aviso. Es una revisión de terceros, no una garantía.
- La licencia se muestra siempre; si falta (a la mayoría de las skills y a todos los agentes del catálogo les
  falta ese dato), se dice. Quimera no redistribuye contenido: lo trae cuando la persona lo pide.
- Un agente del catálogo solo agrega instrucciones al **implementador**. Nunca al auditor, y sus campos `tools`
  o `model` no dan permisos ni cambian el modelo elegido.
- «Por empresa» distingue lo oficial de lo hecho por la comunidad. No se copian los logotipos.
- Las cifras son instalaciones de ese catálogo, no de todo el mundo: la pantalla lo dice.

### Nombres, datos y red

- Comandos y herramientas MCP: prefijo `cerebro_`, `apps_` o `biblioteca_`. Errores en mayúsculas con el mismo
  prefijo: `APPS_...: texto`.
- Datos: `<carpeta de datos>/cerebro/`, `/apps/` y `/biblioteca/`, en JSON con campo `version`.
- `.quimera/` dentro de la copia de trabajo está reservada (preguntas y notas) y nunca se sube.
- Nada de claves en notas, lecciones, registros ni contexto (usar `secretos::redactar`).
- Llamadas a internet solo desde `src-tauri` con `reqwest`, que ya está. El motor recibe las respuestas.
  La galería de skills actual consulta desde la interfaz; al ampliarla en L1 se pasa a `src-tauri`.

## 5. Reglas de git

1. `integrado` es la única rama permanente. Siempre debe compilar y pasar pruebas.
2. Ramas cortas: `cerebro/<tarea>` o `apps/<tarea>`. Se borran al unirlas.
3. Antes de unir: `git pull --rebase origin integrado` y pasar la sección 6.
4. **Prohibido** forzar un push a `integrado`.
5. Unir seguido, **al menos dos veces por semana**. No esperar al final.
6. Cada quien hace sus commits con su propia cuenta.
7. Solo A publica versiones. Nadie crea etiquetas `v0.1.*`: disparan una publicación.
8. B, antes de empezar: `git fetch --prune` y partir de `origin/integrado` (las ramas viejas ya no existen).

## 6. Comprobaciones antes de unir

Desde la carpeta `prototipo/`:

```bash
bun install --frozen-lockfile
bun test src
bun run check
bun run build
cargo test --manifest-path fiber-rs/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

Reglas de código: Svelte 5, Tauri y Rust; **solo Bun, nada de Node**; sin dependencias nuevas sin acuerdo;
ningún archivo pasa de 950 líneas; textos en español; todo debe compilar en macOS y Windows.
Hay una prueba conocida que a veces falla en `fiber-rs` (`api::tests::flujo_completo_...`): repetirla.

Neutron y claude-code-templates son MIT: si se copia código, se acredita en `THIRD_PARTY_NOTICES.md`.
No entran: asesores web, estudio de video y voz, ni IA local por ahora.

## 7. Puntos de conexión

| Hito | Qué debe estar unido | Prueba juntos |
|---|---|---|
| H0 | Fase 0 | Las dos PC pasan la sección 6 |
| H1 | A1, A2 · B1, B2 · L1, L2 | Crear una app web, arrancarla y que el reintento use la lección |
| H2 | A3–A6 · B3–B5 · L3, L4 | Un secreto y una prueba tocada salen como `rompe` |
| H3 | A7, A8 · B6–B8 · L5 | Recorrido completo en las dos PC y publicar versión |

## 8. Texto para pegarle a su IA

```text
Trabajas en Quimera. Antes de tocar código lee docs/plan-equipo.md y cúmplelo.
Soy la Persona [A o B]. Mi tarea es [A1, B1, L1...].
Edita solo las carpetas de mi área. Si necesitas un archivo compartido o cambiar un contrato, detente y avísame.
No agregues dependencias, no uses Node y no hagas push sin permiso. Al terminar, corre la sección 6 y dime qué falló.
```
