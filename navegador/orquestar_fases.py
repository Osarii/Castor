"""Ejecuta fases del motor Lodge en serie, con puertas de verificación."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from datetime import datetime, timezone


ROOT = Path(__file__).resolve().parent.parent
WORKSPACE = ROOT / "navegador"
PHASE_FILE = Path(__file__).with_name("fases_motor.json")
STATE_DIR = Path(os.environ.get("LOCALAPPDATA", Path.home())) / "Castor" / "Lodge" / "orquestacion"
STATE_FILE = STATE_DIR / "estado.json"
EXPECTED_BRANCH = "navegador/fase-1"


def run(command: list[str], *, cwd: Path = ROOT, log: Path | None = None) -> str:
    result = subprocess.run(command, cwd=cwd, text=True, encoding="utf-8", errors="replace",
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
    if log is not None:
        log.write_text(result.stdout, encoding="utf-8")
    if result.returncode:
        raise RuntimeError(f"Falló ({result.returncode}): {' '.join(command)}\n{result.stdout[-3000:]}")
    return result.stdout


def digest_tree(directory: Path) -> str:
    digest = hashlib.sha256()
    if not directory.exists():
        return digest.hexdigest()
    for path in sorted(p for p in directory.rglob("*") if p.is_file()):
        if any(part in {"target", "__pycache__", ".git"} for part in path.parts):
            continue
        digest.update(str(path.relative_to(directory)).encode("utf-8"))
        digest.update(path.read_bytes())
    return digest.hexdigest()


def authored_line_limit() -> None:
    extensions = {".rs", ".py", ".toml", ".md", ".json", ".ps1", ".slint"}
    for directory in (WORKSPACE, ROOT / "docs" / "navegador"):
        for path in directory.rglob("*"):
            if not path.is_file() or path.suffix not in extensions:
                continue
            if "target" in path.parts or "__pycache__" in path.parts:
                continue
            if sum(1 for _ in path.open(encoding="utf-8", errors="replace")) > 950:
                raise RuntimeError(f"Supera 950 líneas: {path}")


def load_phases() -> list[dict]:
    phases = json.loads(PHASE_FILE.read_text(encoding="utf-8"))
    ids = [phase["id"] for phase in phases]
    if not phases or len(ids) != len(set(ids)):
        raise RuntimeError("Fases vacías o IDs duplicados")
    return phases


def load_state(branch: str, phases: list[dict]) -> dict:
    if STATE_FILE.exists():
        state = json.loads(STATE_FILE.read_text(encoding="utf-8"))
        if state.get("branch") != branch or state.get("phase_ids") != [p["id"] for p in phases]:
            raise RuntimeError("La rama o el plan cambió; revisa estado.json antes de continuar")
        return state
    return {"branch": branch, "phase_ids": [p["id"] for p in phases], "completed": []}


def save_state(state: dict) -> None:
    STATE_DIR.mkdir(parents=True, exist_ok=True)
    temporary = STATE_FILE.with_suffix(".tmp")
    temporary.write_text(json.dumps(state, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    temporary.replace(STATE_FILE)


def codex_command(model: str) -> list[str]:
    local = Path(os.environ.get("LOCALAPPDATA", "")) / "Programs" / "CodexCLI" / "node_modules" / "@openai" / "codex" / "bin" / "codex.js"
    node = shutil.which("node")
    if local.exists() and node:
        return [node, str(local)]
    cli = shutil.which("codex")
    if cli:
        return [cli]
    raise RuntimeError("No se encontró Codex CLI; instala @openai/codex en la terminal independiente")


def agent_environment() -> dict[str, str]:
    # A CLI launched by Codex Desktop can inherit a read-only permission profile.
    return {key: value for key, value in os.environ.items()
            if not key.startswith("CODEX_") or key == "CODEX_HOME"}


def phase_prompt(phase: dict) -> str:
    return f"""Fase {phase['id']} del motor Rust de Lodge: {phase['task']}
Contrato fijo: browser-core expone APIs Rust; no depende de la interfaz. Conserva red HTTP(S), cancelación, límites, bloqueo antes de red y pruebas existentes. Toda entrada remota es hostil; limita memoria, tiempo y cantidad. Prueba nueva obligatoria: {phase['test']}.
Lee únicamente los archivos Rust y pruebas necesarios para esta fase. No leas planes, documentación, historial ni otros módulos salvo una dependencia directa. Edita solo navegador/browser-core. No toques la interfaz, plans/ ni otros proyectos. Solo terminal; sin GUI, subagentes, commit ni push. Máximo 950 líneas por archivo escrito a mano. Ejecuta pruebas del módulo afectado.
Si no puedes completarla, responde blocked. Último mensaje: SOLO JSON válido con phase="{phase['id']}", status="complete" o "blocked", summary (cadena), evidence (lista de cadenas) y remaining (lista de cadenas)."""


def launch_phase(cli: list[str], model: str, phase: dict, log_dir: Path) -> dict:
    phase_id = phase["id"]
    answer = log_dir / f"{phase_id}-respuesta.json"
    transcript = log_dir / f"{phase_id}-agente.log"
    answer.unlink(missing_ok=True)
    command = cli + ["--no-daemon", "--dangerously-bypass-approvals-and-sandbox",
                     "exec", "--ignore-user-config", "--ephemeral", "-C", str(ROOT), "-m", model,
                     "-c", 'model_reasoning_effort="low"', "-o", str(answer), "-"]
    print(f"\n{phase_id}: {phase['title']}\nAgente: {model} / low\nRegistro: {transcript}", flush=True)
    with transcript.open("w", encoding="utf-8") as output:
        result = subprocess.run(command, input=phase_prompt(phase), text=True,
                                encoding="utf-8", errors="replace", stdout=output,
                                stderr=subprocess.STDOUT, cwd=ROOT, env=agent_environment(), check=False)
    if result.returncode != 0 or not answer.exists():
        raise RuntimeError(f"Agente falló o no entregó respuesta JSON; revisa {transcript}")
    report = json.loads(answer.read_text(encoding="utf-8"))
    if report.get("phase") != phase_id or report.get("status") != "complete":
        raise RuntimeError(f"Fase no completada: {answer}")
    if not isinstance(report.get("evidence"), list) or not report["evidence"]:
        raise RuntimeError(f"Falta evidencia: {answer}")
    return report


def verify_phase(phase: dict, log_dir: Path, before: dict[str, str] | None) -> None:
    phase_id = phase["id"]
    if before is not None:
        if digest_tree(WORKSPACE / "browser-core" / "src") == before["engine"]:
            if phase_id != "F12" or digest_tree(WORKSPACE / "browser-core" / "tests") == before["tests"]:
                raise RuntimeError("El motor no cambió en esta fase")
        for name, directory in (("plans", ROOT / "plans"), ("interfaz", WORKSPACE / "host-native")):
            if digest_tree(directory) != before[name]:
                raise RuntimeError(f"El agente modificó {name}; detener y revisar")
        if run(["git", "rev-parse", "HEAD"]).strip() != before["head"]:
            raise RuntimeError("El agente cambió HEAD; detener y revisar")
    if run(["git", "branch", "--show-current"]).strip() != EXPECTED_BRANCH:
        raise RuntimeError("El agente cambió de rama")
    authored_line_limit()
    run(["cargo", "fmt", "--all"], cwd=WORKSPACE, log=log_dir / f"{phase_id}-formatear.log")
    run(["cargo", "fmt", "--all", "--check"], cwd=WORKSPACE, log=log_dir / f"{phase_id}-fmt.log")
    listing = run(["cargo", "test", "-p", "quimera-browser-core", "--all-features", "--", "--list"],
                  cwd=WORKSPACE, log=log_dir / f"{phase_id}-lista-pruebas.log")
    if phase["test"] not in listing:
        raise RuntimeError(f"Falta la prueba de aceptación {phase['test']}")
    acceptance = run(["cargo", "test", "-p", "quimera-browser-core", "--all-features", phase["test"]],
                     cwd=WORKSPACE, log=log_dir / f"{phase_id}-aceptacion.log")
    if not re.search(r"test [^\n]*" + re.escape(phase["test"]) + r"[^\n]* \.\.\. ok", acceptance):
        raise RuntimeError(f"La prueba de aceptación no se ejecutó o quedó ignorada: {phase['test']}")
    run(["cargo", "test", "--workspace", "--all-features"], cwd=WORKSPACE,
        log=log_dir / f"{phase_id}-tests.log")
    run(["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        cwd=WORKSPACE, log=log_dir / f"{phase_id}-clippy.log")
    run(["git", "diff", "--check"], log=log_dir / f"{phase_id}-diff.log")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", default="gpt-6-luna", help="Modelo de Codex; esfuerzo siempre low")
    parser.add_argument("--dry-run", action="store_true", help="Muestra fases sin lanzar agentes")
    parser.add_argument("--max-phases", type=int, default=None, help="Límite opcional de fases por corrida")
    parser.add_argument("--recover-last", action="store_true", help="Revalida la última entrega sin llamar al modelo")
    args = parser.parse_args()
    phases = load_phases()
    branch = run(["git", "branch", "--show-current"]).strip()
    if branch != EXPECTED_BRANCH:
        raise RuntimeError(f"Rama actual {branch!r}; se requiere {EXPECTED_BRANCH}")
    state = load_state(branch, phases)
    pending = [phase for phase in phases if phase["id"] not in state["completed"]]
    if args.max_phases is not None:
        if args.max_phases < 1:
            parser.error("--max-phases debe ser positivo")
        pending = pending[:args.max_phases]
    if args.dry_run:
        for phase in pending:
            print(f"{phase['id']}: {phase['title']} [{phase['test']}]")
        return 0
    cli = codex_command(args.model)
    run(cli + ["--version"])
    STATE_DIR.mkdir(parents=True, exist_ok=True)
    lock = STATE_DIR / "ejecucion.lock"
    try:
        lock_fd = os.open(lock, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    except FileExistsError as error:
        raise RuntimeError(f"Ya hay una corrida o quedó un candado antiguo: {lock}") from error
    os.write(lock_fd, str(os.getpid()).encode("ascii"))
    os.close(lock_fd)
    try:
        if args.recover_last and pending:
            latest = max((path for path in STATE_DIR.iterdir() if path.is_dir()), default=None)
            if latest is None:
                raise RuntimeError("No hay entrega previa para recuperar")
            phase = pending.pop(0)
            answer = latest / f"{phase['id']}-respuesta.json"
            if not answer.exists():
                raise RuntimeError(f"No existe respuesta de {phase['id']} en {latest}")
            report = json.loads(answer.read_text(encoding="utf-8"))
            if report.get("phase") != phase["id"] or report.get("status") != "complete":
                raise RuntimeError("La respuesta previa no declara la fase completa")
            verify_phase(phase, latest, None)
            state["completed"].append(phase["id"])
            save_state(state)
            print(f"{phase['id']} recuperada y verificada; continúa la siguiente fase.", flush=True)
        if not pending:
            return 0
        return execute_pending(cli, args.model, pending, state)
    finally:
        lock.unlink(missing_ok=True)


def execute_pending(cli: list[str], model: str, pending: list[dict], state: dict) -> int:
    log_dir = STATE_DIR / datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    log_dir.mkdir()
    print(f"Estado: {STATE_FILE}\nRegistros: {log_dir}", flush=True)
    for phase in pending:
        before = {"engine": digest_tree(WORKSPACE / "browser-core" / "src"),
                  "tests": digest_tree(WORKSPACE / "browser-core" / "tests"),
                  "plans": digest_tree(ROOT / "plans"),
                  "interfaz": digest_tree(WORKSPACE / "host-native"),
                  "head": run(["git", "rev-parse", "HEAD"]).strip()}
        launch_phase(cli, model, phase, log_dir)
        verify_phase(phase, log_dir, before)
        state["completed"].append(phase["id"])
        save_state(state)
        print(f"{phase['id']} verificada; continúa la siguiente fase.", flush=True)
    print("Todas las fases programadas para esta corrida quedaron verificadas.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, RuntimeError, json.JSONDecodeError) as error:
        print(f"DETENIDO: {error}", file=sys.stderr)
        sys.exit(1)
