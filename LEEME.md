# Paquete de migración a la Mac mini (2026-12-13)

Todo lo que la instancia de Claude de la Mac nueva necesita para continuar Quimera:

| Archivo | Para qué |
|---|---|
| `PROMPT-CLAUDE-MAC-NUEVA.md` | El prompt que se pega en el Claude nuevo |
| `memory/` | La memoria completa de Claude (89 archivos, incluye `MEMORY.md`) |
| `instalar-memoria.sh` | Pone `memory/` donde Claude la lee, sin pisar nada |
| `revisar-mac-nueva.sh` | Diagnóstico de solo lectura: qué falta en la Mac nueva |

Esta rama (`migracion-mac`) no comparte historia con el código: es solo este paquete. Repo privado.

## Pasos en la Mac nueva

```bash
# 1. Herramientas mínimas
xcode-select --install

# 2. Entrar a GitHub (necesitas gh o un token) y clonar
gh auth login
gh repo clone Osarii/Castor ~/Documents/Castor
cd ~/Documents/Castor && git checkout integrado

# 3. Traer este paquete a una carpeta aparte
git fetch origin migracion-mac
git worktree add ~/Documents/migracion-mac origin/migracion-mac

# 4. Instalar la memoria (la ruta del clon es la que Claude va a mirar)
bash ~/Documents/migracion-mac/instalar-memoria.sh ~/Documents/Castor

# 5. Revisar qué falta
REPO=~/Documents/Castor bash ~/Documents/migracion-mac/revisar-mac-nueva.sh --pruebas
```

6. Abre Claude **dentro de `~/Documents/Castor`** (si lo abres en otra carpeta, no lee la memoria) y pega el contenido de `PROMPT-CLAUDE-MAC-NUEVA.md` desde la línea `---`.

## Qué NO viaja
Conversaciones anteriores, inicios de sesión (Claude, Codex, Gravity/`agy`, Gemini, GitHub), el llavero, `node_modules` y la app compilada. Esos se rehacen en la Mac nueva.
