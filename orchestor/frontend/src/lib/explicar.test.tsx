import { render, screen } from "@testing-library/react"
import { ErrorHumano } from "@/components/ui/error-humano"
import { ChatPanel } from "@/components/workspace/panels"
import { describe, it, expect } from "vitest"
import fs from "node:fs"
import path from "node:path"
import { explicar, explicarEvento, type Gravedad } from "./explicar"
import type { RunEvent } from "./api"

describe("Catálogo de explicaciones humanas (explicar)", () => {
  const PRIORITY_1_CODES = [
    "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED",
    "AUDIT_NOT_PASSED",
    "AUDIT_BLOCK",
    "AUDIT_UNAVAILABLE",
    "TESTS_FAILED",
    "OBJECTIVE_UNVERIFIED",
    "PREVIOUS_PHASE_NOT_VERIFIED",
    "NOT_STARTED",
    "PHASE_BUDGET_EXHAUSTED",
    "MISSION_BUDGET_EXHAUSTED",
    "RUN_INTERRUPTED_BY_SHUTDOWN",
    "SCOPE_VIOLATION",
    "CANDIDATE_NOT_IMMUTABLE",
    "CANCELLED",
    "PROVIDER_AUTH_FAILED",
    "PROVIDER_API_ERROR",
    "PROVIDER_OUTPUT_LIMIT",
    "PROCESS_TERMINATION_UNCONFIRMED",
    "IMPLEMENTER_CONTAINMENT_UNPROVEN",
    "PROVIDER_NETWORK_DENIED",
    "CODEX_STARTUP_DENIED",
    "CODEX_HOME_NOT_ISOLATED",
    "CODEX_DANGER_FULL_ACCESS_OUTSIDE_PROFILE",
    "ISOLATION_UNAVAILABLE",
    "TEST_SANDBOX_UNAVAILABLE",
    "TEST_SANDBOX_INEFFECTIVE",
    "TEST_SOCKET_DIR_TOO_LONG",
    "ORCH_M0S_GIT_IDENTITY",
    "WORKTREE_NAME_TOO_LONG",
    "PROJECT_NOT_CLEAN",
    "STALE_BASE",
    "CANDIDATE_CHANGED_DURING_TESTS",
    "CANDIDATE_CHANGED_DURING_AUDIT",
    "PHASED_PLAN_INVALID",
    "PHASED_PROPOSAL_INVALID",
    "PLANNER_POLICY_INVALID",
    "PHASED_MANIFEST_TEST_COMMAND_MISMATCH",
    "MISSION_JSON_INVALID",
    "AUDIT_JSON_INVALID",
    "UNVERIFIABLE_OBJECTIVE",
    "TOO_MANY_PHASES",
    "MAX_TOTAL_INVOCATIONS",
    "DEPENDENCY_INSTALL_FAILED",
    "DEPENDENCY_LOCKFILE_REQUIRED",
    "DEPENDENCY_LOCKFILE_MUTATED",
    "DEPENDENCY_NODE_MODULES_NOT_IGNORED",
    "CANDIDATE_DIRTY_AFTER_INSTALL",
    "NON_REGISTRY_PACKAGE",
    "ADVISORY_ONLY_REPAIR",
    "TESTS_FAILED_AFTER_AUDIT_PASS",
    "IMPLEMENTER_SCOPE_VIOLATION",
    "UNROUTABLE_FINDINGS",
    "AUDIT_PASS_WITH_FINDINGS",
    "IMPLEMENTER_INCOMPLETE",
    "PROVIDER_UNAVAILABLE",
    "PROVIDER_RATE_LIMIT",
    "PROVIDER_OVERLOADED",
    "PROVIDER_CONNECTION_ERROR",
    "OPERATOR_AUTHORIZATION_REQUIRED",
    "UNAUTHORIZED",
    "CLIENT_REQUIRED",
    "API_UNREACHABLE",
    "MISSION_S0_REQUIRED",
    "MISSION_DISABLED",
    "LIVE_EXECUTION_DISABLED",
  ]

  const EXPECTED_GRAVEDAD: Record<string, Gravedad> = {
    TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED: "exito",
    NOT_STARTED: "info",
    CANCELLED: "aviso",
    ADVISORY_ONLY_REPAIR: "aviso",
    AUDIT_PASS_WITH_FINDINGS: "aviso",
    IMPLEMENTER_INCOMPLETE: "aviso",
    OPERATOR_AUTHORIZATION_REQUIRED: "aviso",
    LIVE_EXECUTION_DISABLED: "aviso",
  }

  // 1. Tabla de explicar()
  it("1. cubre todos los códigos de g8-codigos.txt y prioridad 1 sin caer en respaldo ni llevar el código en el título", () => {
    const fixturePath = path.resolve(__dirname, "__fixtures__/codigos.txt")
    const content = fs.readFileSync(fixturePath, "utf-8")
    const lines = content.split("\n").map(l => l.trim()).filter(l => l && !l.startsWith("#"))
    const codes = Array.from(new Set(lines.map(l => l.split("|")[0].trim())))

    expect(codes.length).toBe(403)

    for (const code of codes) {
      const exp = explicar(code)

      // Devuelve titulo y detalle no vacíos
      expect(exp.titulo).toBeTruthy()
      expect(exp.titulo.trim().length).toBeGreaterThan(0)
      expect(exp.detalle).toBeTruthy()
      expect(exp.detalle.trim().length).toBeGreaterThan(0)

      // No cae en el respaldo genérico
      expect(exp.titulo).not.toBe("El motor detuvo la ejecución por una comprobación de seguridad")
      expect(exp.titulo).not.toBe("Aviso del motor")

      // No lleva el código en mayúsculas dentro del título
      expect(exp.titulo).not.toContain(code)
    }

    // Comprobar todos los códigos de prioridad 1 (incluso si no estaban en el inventario base)
    for (const p1 of PRIORITY_1_CODES) {
      const exp = explicar(p1)
      expect(exp.titulo).toBeTruthy()
      expect(exp.titulo.trim().length).toBeGreaterThan(0)
      expect(exp.detalle).toBeTruthy()
      expect(exp.detalle.trim().length).toBeGreaterThan(0)

      // No cae en el respaldo genérico
      expect(exp.titulo).not.toBe("El motor detuvo la ejecución por una comprobación de seguridad")
      expect(exp.titulo).not.toBe("Aviso del motor")

      // No lleva el código en mayúsculas dentro del título
      expect(exp.titulo).not.toContain(p1)

      // Debe tener queHacer y gravedad esperada
      expect(exp.queHacer, `queHacer faltante en prioridad 1: ${p1}`).toBeTruthy()
      expect(exp.queHacer!.trim().length).toBeGreaterThan(0)

      const expectedGrav = EXPECTED_GRAVEDAD[p1] ?? "error"
      expect(exp.gravedad, `Gravedad incorrecta para ${p1}`).toBe(expectedGrav)
    }
  })

  // 2. Interpretación con contexto
  it("2. interpreta códigos con contexto de agente, fase y códigos HTTP (503, timed out)", () => {
    // Caso antigravity con 503
    const antigravityExp = explicar("antigravity implementation ERROR", { detalle: "status 503 UNAVAILABLE" })
    expect(antigravityExp.titulo.toLowerCase()).toContain("antigravity")
    expect(antigravityExp.detalle.toLowerCase()).toContain("antigravity")
    expect(antigravityExp.detalle.toLowerCase()).toContain("no disponible")

    // Caso codex repair-1 timed out
    const codexExp = explicar("codex repair-1 timed out")
    expect(codexExp.titulo.toLowerCase()).toContain("codex")
    expect(codexExp.titulo.toLowerCase()).toContain("reparación")
    expect(codexExp.titulo.toLowerCase()).toContain("tiempo")
    expect(codexExp.detalle.toLowerCase()).toContain("agotó el tiempo")
  })

  // 3. Respaldo para códigos desconocidos
  it("3. devuelve respaldo genérico honesto para un código inventado", () => {
    const inventado = "CODIGO_INVENTADO_SEGURIDAD_XYZ"
    const exp = explicar(inventado)
    expect(exp.titulo).toBe("El motor detuvo la ejecución por una comprobación de seguridad")
    expect(exp.detalle).toContain("codigo inventado seguridad xyz")
    expect(exp.detalle).toContain("Revisa los detalles técnicos o consulta el registro")
    expect(exp.codigo).toBe(inventado)
    expect(exp.gravedad).toBe("error")

    const expAviso = explicar(inventado, { gravedad: "aviso" })
    expect(expAviso.titulo).toBe("Aviso del motor")
    expect(expAviso.gravedad).toBe("aviso")
  })

  // 4. Eventos del motor en lenguaje humano
  it("4. explica los eventos del motor en lenguaje humano y suprime el ruido", () => {
    // Ruido suprimido
    const outEvent: RunEvent = { id: 1, type: "provider_output", text: "bytes output" }
    expect(explicarEvento(outEvent)).toBeNull()

    const stateIntermediate: RunEvent = { id: 2, type: "provider_state", agent: "codex", final: false } as any
    expect(explicarEvento(stateIntermediate)).toBeNull()

    // Eventos que producen frases humanas
    const planEvent: RunEvent = {
      id: 3,
      type: "provider_started",
      provider: "claude",
      role: "supervisor",
      phase_index: 2,
      phase: "frontend-ui",
    } as any
    const planExp = explicarEvento(planEvent)
    expect(planExp).not.toBeNull()
    expect(planExp!.texto).toContain("Claude está planificando")
    expect(planExp!.texto).toContain("frontend-ui")

    const compEvent: RunEvent = {
      id: 4,
      type: "provider_completed",
      agent: "codex",
      phase: "implementation",
      files: ["a.ts", "b.ts", "c.ts"],
    } as any
    const compExp = explicarEvento(compEvent)
    expect(compExp).not.toBeNull()
    expect(compExp!.texto).toContain("Codex terminó su implementación")
    expect(compExp!.texto).toContain("3 archivos")

    const testEvent: RunEvent = {
      id: 5,
      type: "tests_completed",
      passed: 29,
      total: 29,
      exit_code: 0,
      failed: 0,
    } as any
    const testExp = explicarEvento(testEvent)
    expect(testExp).not.toBeNull()
    expect(testExp!.texto).toBe("El motor ejecutó las pruebas: 29 de 29 correctas")
    expect(testExp!.gravedad).toBe("exito")

    const auditEvent: RunEvent = {
      id: 6,
      type: "audit_completed",
      verdict: "REPAIR",
      findings: [{ problem: "Missing null check" }],
    } as any
    const auditExp = explicarEvento(auditEvent)
    expect(auditExp).not.toBeNull()
    expect(auditExp!.texto).toContain("El auditor pidió una reparación")
    expect(auditExp!.texto).toContain("1 problema bloqueante")

    // Eventos A6
    const retryEvent: RunEvent = {
      id: 7,
      type: "provider_retry",
      provider: "antigravity",
      phase: "implementation",
      reason: "PROVIDER_UNAVAILABLE",
      attempt: 2,
    } as any
    const retryExp = explicarEvento(retryEvent)
    expect(retryExp).not.toBeNull()
    expect(retryExp!.texto).toBe("Antigravity: servicio no disponible, reintentando (2/2)")

    const doctorEvent: RunEvent = {
      id: 8,
      type: "codex_doctor_probe",
      attempt: 1,
      provider_reachability: { status: "OK" },
      websocket_reachability: { status: "OK" },
    } as any
    const doctorExp = explicarEvento(doctorEvent)
    expect(doctorExp).not.toBeNull()
    expect(doctorExp!.texto).toBe("Comprobando la red de Codex (intento 1): correcta")

    const schedEvent: RunEvent = { id: 9, type: "scheduler_state" } as any
    const schedExp = explicarEvento(schedEvent)
    expect(schedExp).not.toBeNull()
    expect(schedExp!.texto).toBe("El motor organizó el plan")
  })

  // 5. Pantallas
  it("5. al renderizar la cabecera con ORCH_M0S_GIT_IDENTITY se ve el texto humano y el código en Detalles técnicos; lo mismo en la tarjeta de evidencia con AUDIT_NOT_PASSED", () => {
    // A) Cabecera con motivo ORCH_M0S_GIT_IDENTITY
    const { unmount: unmountHeader } = render(
      <header>
        <ErrorHumano codigo="ORCH_M0S_GIT_IDENTITY" compact />
      </header>
    )
    expect(screen.getByText("No se pudo preparar el espacio de trabajo de un agente")).toBeInTheDocument()
    expect(screen.getByText("Detalles técnicos")).toBeInTheDocument()
    expect(screen.getByText("ORCH_M0S_GIT_IDENTITY", { selector: "header span" })).toBeInTheDocument()
    unmountHeader()

    // B) Tarjeta de evidencia con AUDIT_NOT_PASSED
    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={() => Promise.resolve(true)}
        sending={false}
        error={null}
        mode="single"
        provider="codex"
        runEvents={[
          { id: 1, type: "run_started", mode: "single", provider: "codex" },
          { id: 2, type: "run_finished", status: "FAILED", result: { mission_reason: "AUDIT_NOT_PASSED" } },
        ]}
      />
    )

    expect(screen.getByText("El auditor no aprobó el resultado")).toBeInTheDocument()
    expect(screen.getByText("AUDIT_NOT_PASSED")).toBeInTheDocument()
    expect(screen.getAllByText("Detalles técnicos").length).toBeGreaterThan(0)
  })

  // 6. Prueba específica de corrección: ORCH_M0S_GIT_IDENTITY no afirma causa concreta ("largo")
  it("6. asegura que el detalle de ORCH_M0S_GIT_IDENTITY no contiene 'largo' y explica que no se pudo confirmar la carpeta", () => {
    const exp = explicar("ORCH_M0S_GIT_IDENTITY")
    expect(exp.detalle.toLowerCase()).not.toContain("largo")
    expect(exp.detalle).toContain("El motor no pudo confirmar que la carpeta de trabajo de Git es la que él creó")
    expect(exp.queHacer).not.toContain("longitud")

    // Y también para el prefijo dinámico
    const expDyn = explicar("ORCH_M0S_CUSTOM_UNKNOWN")
    expect(expDyn.detalle.toLowerCase()).not.toContain("largo")
    expect(expDyn.detalle).toContain("El motor no pudo confirmar que la carpeta de trabajo de Git es la que él creó")
  })

  // 7. Prueba específica de corrección: PREVIOUS_PHASE_NOT_VERIFIED qué hacer
  it("7. asegura que PREVIOUS_PHASE_NOT_VERIFIED tiene el qué hacer centrado en la revisión de la fase anterior", () => {
    const exp = explicar("PREVIOUS_PHASE_NOT_VERIFIED")
    expect(exp.queHacer).toBe("Revisa por qué falló la fase anterior; esta fase no llegó a ejecutarse.")
  })

  // 8. Prueba específica de corrección 2: 503 con agente desconocido no produce "de del" y sí "del proveedor"
  it("8. asegura que el texto 503 con agente desconocido no contiene 'de del' y sí contiene 'del proveedor'", () => {
    const exp = explicar("desconocidobot implementation ERROR", { detalle: "status 503 UNAVAILABLE" })
    expect(exp.detalle).not.toContain("de del")
    expect(exp.detalle).toContain("del proveedor")
    expect(exp.detalle).toBe(`Desconocidobot no pudo terminar su parte: su servicio respondió "no disponible" (503). Suele ser un fallo temporal del proveedor; vuelve a intentarlo.`)

    // Para los tres conocidos queda con "de Google", "de Anthropic", "de OpenAI"
    const expAntigravity = explicar("antigravity implementation ERROR", { detalle: "status 503" })
    expect(expAntigravity.detalle).toContain("de Google")

    const expClaude = explicar("claude implementation ERROR", { detalle: "status 503" })
    expect(expClaude.detalle).toContain("de Anthropic")

    const expCodex = explicar("codex implementation ERROR", { detalle: "status 503" })
    expect(expCodex.detalle).toContain("de OpenAI")
  })
})
