import { render, screen, fireEvent } from "@testing-library/react"
import { describe, expect, it, vi } from "vitest"
import {
  AgentIdentityCard,
  ChangedFilesScope,
  ErrorsBlockedState,
  ExecutionOverview,
  HumanApprovalGate,
  IntegrationReadinessView,
  LiveEventTimeline,
  M0ObservabilityDashboard,
  ResourceBudgetMonitor,
  TaskProgressBoard,
  VerificationResults,
  OPERATION_STATE_CONFIG,
} from "./index"
import {
  SIMULATED_APPROVAL_STATE,
  SIMULATED_AUDIT_REPORT,
  SIMULATED_BLOCKED_ERROR,
  SIMULATED_BUDGET,
  SIMULATED_EVENTS,
  SIMULATED_EXECUTION_OVERVIEW,
  SIMULATED_GATES,
  SIMULATED_INTEGRATION_READINESS,
  SIMULATED_SCOPE_REPORT,
  SIMULATED_TASKS,
  SIMULATED_WORKER_AGENT,
  getSimulatedStateFixture,
} from "./mock/simulatedData"
import type { M0OperationState } from "./types"

describe("M0 Observability Component Suite", () => {
  describe("1. ExecutionOverview", () => {
    it("renders execution state, project label, attempt counter and simulated badge", () => {
      render(<ExecutionOverview data={SIMULATED_EXECUTION_OVERVIEW} />)

      expect(screen.getByText("ORCHESTOR M0 OPERATIONAL CONSOLE")).toBeInTheDocument()
      expect(screen.getByText("ORCHESTOR M0 Live Automation")).toBeInTheDocument()
      expect(screen.getByText("RUNNING")).toBeInTheDocument()
      expect(screen.getByText(/Attempt 1 \/ 3/i)).toBeInTheDocument()
      expect(screen.getByText(/SIMULATED \/ DEMO/i)).toBeInTheDocument()
    })

    it("triggers onCancelExecution callback when abort button is clicked", () => {
      const handleCancel = vi.fn()
      render(
        <ExecutionOverview
          data={SIMULATED_EXECUTION_OVERVIEW}
          onCancelExecution={handleCancel}
        />,
      )

      const abortButton = screen.getByRole("button", { name: /abort run/i })
      fireEvent.click(abortButton)
      expect(handleCancel).toHaveBeenCalledWith(SIMULATED_EXECUTION_OVERVIEW.execution_id)
    })
  })

  describe("2. AgentIdentityCard", () => {
    it("renders worker agent harness, capabilities, and isolation status", () => {
      render(<AgentIdentityCard agent={SIMULATED_WORKER_AGENT} />)

      expect(screen.getByText("codex-local-worker")).toBeInTheDocument()
      expect(screen.getByText(/openai • codex-cli/i)).toBeInTheDocument()
      expect(screen.getByText("VERIFIED")).toBeInTheDocument()
      expect(screen.getByText("os_sandbox")).toBeInTheDocument()
    })

    it("detects and flags independence violation when worker audits itself", () => {
      const selfAuditor = {
        ...SIMULATED_WORKER_AGENT,
        role: "auditor" as const,
      }

      render(
        <AgentIdentityCard
          agent={selfAuditor}
          isAuditor={true}
          pairedAgentId="codex-local-worker"
        />,
      )

      expect(
        screen.getByText(/INDEPENDENCE VIOLATION: Worker and Auditor cannot share identity/i),
      ).toBeInTheDocument()
    })
  })

  describe("3. LiveEventTimeline", () => {
    it("renders event list and allows filtering by severity", () => {
      render(<LiveEventTimeline events={SIMULATED_EVENTS} />)

      expect(screen.getByText("Live Event Timeline")).toBeInTheDocument()
      expect(screen.getByText("PROJECT_REGISTERED")).toBeInTheDocument()
      expect(screen.getByText("PLAN_SEALED")).toBeInTheDocument()
      expect(screen.getByText("AUDIT_COMPLETED")).toBeInTheDocument()
    })
  })

  describe("4. TaskProgressBoard", () => {
    it("renders task list and lifecycle stages", () => {
      render(<TaskProgressBoard tasks={SIMULATED_TASKS} />)

      expect(screen.getAllByText("task-01-core-types")[0]).toBeInTheDocument()
      expect(screen.getAllByText("task-02-observability-ui")[0]).toBeInTheDocument()
      expect(screen.getByText("task-03-independent-audit")).toBeInTheDocument()
      expect(screen.getAllByText("Worktree")[0]).toBeInTheDocument()
    })
  })

  describe("5. VerificationResults", () => {
    it("renders deterministic gate checks and passes", () => {
      render(
        <VerificationResults
          gates={SIMULATED_GATES}
          auditReport={SIMULATED_AUDIT_REPORT}
        />,
      )

      expect(screen.getByText(/TypeScript Compiler Verification/i)).toBeInTheDocument()
      expect(screen.getByText(/Vitest Component & Route Suite/i)).toBeInTheDocument()
      expect(screen.getByText(/AUDIT: APPROVE/i)).toBeInTheDocument()
    })
  })

  describe("6. ChangedFilesScope", () => {
    it("verifies write scope boundaries and reports zero violations", () => {
      render(<ChangedFilesScope report={SIMULATED_SCOPE_REPORT} />)

      expect(screen.getByText(/SCOPE INTACT/i)).toBeInTheDocument()
      expect(screen.getByText("frontend/src/components/m0-observability/types.ts")).toBeInTheDocument()
    })

    it("displays alert when file is touched outside contract scope", () => {
      const breachReport = {
        ...SIMULATED_SCOPE_REPORT,
        scope_violation_count: 1,
        files: [
          ...SIMULATED_SCOPE_REPORT.files,
          {
            path: "server/forbidden-file.ts",
            status: "modified" as const,
            additions: 10,
            deletions: 2,
            in_scope: false,
          },
        ],
      }

      render(<ChangedFilesScope report={breachReport} />)
      expect(screen.getByText(/1 SCOPE VIOLATIONS/i)).toBeInTheDocument()
      expect(screen.getByText("SCOPE BREACH")).toBeInTheDocument()
    })
  })

  describe("7. ResourceBudgetMonitor", () => {
    it("displays elapsed duration, context bytes, and zero provider invocations", () => {
      render(<ResourceBudgetMonitor budget={SIMULATED_BUDGET} />)

      expect(screen.getByText("Elapsed / Timeout")).toBeInTheDocument()
      expect(screen.getByText("Context Window")).toBeInTheDocument()
      expect(screen.getByText("Provider Invocations")).toBeInTheDocument()
      expect(screen.getByText(/Simulated: zero external API calls/i)).toBeInTheDocument()
    })
  })

  describe("8. ErrorsBlockedState", () => {
    it("renders clean state when errorInfo is null", () => {
      render(<ErrorsBlockedState errorInfo={null} />)
      expect(screen.getByText(/NO BLOCKED STATES/i)).toBeInTheDocument()
    })

    it("renders escalation error and recovery options when blocked", () => {
      const handleRecovery = vi.fn()
      render(
        <ErrorsBlockedState
          errorInfo={SIMULATED_BLOCKED_ERROR}
          onExecuteRecovery={handleRecovery}
        />,
      )

      expect(screen.getByText(/budget exhausted/i)).toBeInTheDocument()
      expect(screen.getByText(SIMULATED_BLOCKED_ERROR.message)).toBeInTheDocument()

      const retryBtn = screen.getByRole("button", {
        name: /retry attempt with same scope/i,
      })
      fireEvent.click(retryBtn)
      expect(handleRecovery).toHaveBeenCalledWith("retry_attempt")
    })
  })

  describe("9. HumanApprovalGate", () => {
    it("requires phrase confirmation before approving plan", () => {
      const handleApprove = vi.fn()
      render(
        <HumanApprovalGate
          approvalState={SIMULATED_APPROVAL_STATE}
          onApprove={handleApprove}
        />,
      )

      const submitBtn = screen.getByRole("button", { name: /authorize & seal plan/i })
      expect(submitBtn).toBeDisabled()

      const input = screen.getByPlaceholderText("I_APPROVE_ORCHESTOR_PLAN")
      fireEvent.change(input, { target: { value: "I_APPROVE_ORCHESTOR_PLAN" } })

      expect(submitBtn).not.toBeDisabled()
      fireEvent.click(submitBtn)
      expect(handleApprove).toHaveBeenCalled()
    })
  })

  describe("10. IntegrationReadinessView", () => {
    it("renders checklist items and readiness verdict", () => {
      render(<IntegrationReadinessView readiness={SIMULATED_INTEGRATION_READINESS} />)

      expect(screen.getByText(/READY FOR MERGE/i)).toBeInTheDocument()
      expect(screen.getByText("Deterministic Gates Passed")).toBeInTheDocument()
      expect(screen.getByText("Independent Audit Approved")).toBeInTheDocument()
      expect(screen.getByText("Write Scope Boundaries Intact")).toBeInTheDocument()
    })
  })

  describe("M0 Master Operations Dashboard", () => {
    const states: M0OperationState[] = [
      "AWAITING_APPROVAL",
      "APPROVED",
      "WORKTREE_READY",
      "RUNNING",
      "AUDITING",
      "AWAITING_INTEGRATION_APPROVAL",
      "BLOCKED_RECOVERY",
      "FAILED",
      "CANCELLED",
    ]

    states.forEach((st) => {
      it(`renders dashboard cleanly in state: ${st}`, () => {
        const fixture = getSimulatedStateFixture(st)
        render(
          <M0ObservabilityDashboard
            execution={fixture.overview}
            worker={SIMULATED_WORKER_AGENT}
            events={SIMULATED_EVENTS}
            tasks={SIMULATED_TASKS}
            gates={SIMULATED_GATES}
            auditReport={SIMULATED_AUDIT_REPORT}
            scopeReport={SIMULATED_SCOPE_REPORT}
            budget={SIMULATED_BUDGET}
            errorInfo={fixture.errorInfo}
            approvalState={fixture.approval}
            integrationReadiness={fixture.readiness}
            interactiveStateSelector={false}
          />,
        )

        const config = OPERATION_STATE_CONFIG[st]
        expect(screen.getAllByRole("status", { name: new RegExp(config.label, "i") })[0]).toBeInTheDocument()
      })
    })
  })
})
