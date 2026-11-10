# Project_Osari — Tooling, Research & Future Improvements Backlog

**Status:** Active planning document  
**Purpose:** Single source of truth for tools, plugins, skills, repositories, architectural ideas, and post-MVP improvements that may help Project_Osari.

> **Core rule:** Do not implement a new tool or improvement merely because it looks useful. Record it here first. Finish the current product milestone, then adopt only the items whose prerequisites are satisfied and whose value is demonstrated.

**Last updated:** 2026-10-21  
**Canonical location:** `ORCHESTOR_MVP_REAL_001/orchestor/docs/roadmap/` (earlier copies in the M0/M1/ANTIGRAVITY worktrees and in Downloads are older snapshots).

> **Current milestone (2026-10-21): F8 — first real end-to-end phased run.** F0–F7, the F6b+F7 integration and the F8A–F8D corrections are approved (uncommitted, cumulative in `ORCHESTOR_F8D`). Real attempts so far: #1 Claude CLI 401 · #2 plan over validator limits · #3 Codex startup denied by the OS sandbox · #4 Codex starts but its network is denied (F8E in progress). See **section 13** for the lessons and the ideas they produced.
>
> **Historical context:** references below to the RA Bridge, N05, the three RA deliveries and FULL_LOOP_001 describe the gates of the earlier M0/M1 stage. They are kept for traceability; the current gate is F8, not those items.

---

## 1. Adoption policy

Every new tool, skill, MCP server, repository, framework, or improvement must be classified as one of:

- **INSTALL NOW** — directly helps the current architecture/research phase with low risk.
- **ENABLE WHEN BASE EXISTS** — valuable, but only after the corresponding subsystem is stable.
- **STUDY SOURCE NOW** — inspect architecture/code for reusable patterns; do not make it a runtime dependency yet.
- **POST-MVP** — useful after the hackathon core is complete.
- **REJECT / DEFER** — unnecessary, overlapping, too risky, or premature.

Before installing any third-party Agent Skill:

1. Run a SkillSpector static scan.
2. Review source repository, license, scripts, permissions, and hooks.
3. Check overlap with existing Project_Osari rules and skills.
4. Prefer project-scoped installation over global installation.
5. Record the decision in this document.

Do not install large skill bundles if only one or two skills are needed.

---

# 2. Install / keep now

## 2.1 Superpowers — ACTIVE / P0

**Role:** Development methodology and disciplined execution.

Useful capabilities:

- brainstorming
- writing plans
- Git worktrees
- subagent-driven development
- TDD
- systematic debugging
- code review
- verification before completion
- branch completion

**Decision:** Install/use now.

**Constraint:** Project_Osari rules remain authoritative when they conflict with generic methodology.

**2026-10-17 clarification:** Superpowers was already tracked as ACTIVE / P0 in this file. The new research item below is **not a second installation request**. It concerns a later, *curated and version-pinned* mapping of selected skills to ORCHESTOR phase contracts and test gates. Do not enable broad mandatory hooks or automatic Git integration without separate authorization.

---

## 2.2 Graphify — ACTIVE / P0

**Role:** Repository structure intelligence and Context Broker research.

Use for:

- Tree-Sitter/AST extraction
- symbol relationships
- imports/dependencies
- repository graph
- incremental analysis
- structural context discovery

**Installation scope:** Project only.

**Current mode:** Soft/default integration. Do not enable strict mode yet.

**Why now:** It can help Claude understand Project_Osari while also serving as a real candidate for the future Context Broker.

**Validation requirement:** Benchmark Graphify in the Context Broker spike. Do not treat vendor benchmark numbers as Project_Osari results.

---

## 2.3 SkillSpector — ACTIVE SECURITY GATE / P0

**Role:** Pre-install security scanner for third-party Agent Skills.

Check for:

- prompt injection
- data exfiltration
- excessive agency
- dangerous scripts
- privilege escalation
- supply-chain issues
- tool poisoning
- memory poisoning
- unsafe permissions

**Decision:** Install now as an external security tool.

**Project rule:** No new third-party skill is considered approved until scanned and manually reviewed.

---

## 2.4 Claude Code Setup — ACTIVE / P0

**Role:** Read-only auditor of Claude Code configuration.

Use it to recommend:

- useful MCP servers
- skills
- hooks
- subagents
- slash commands

**Decision:** Install/use now.

**Rule:** Recommendations are not automatically installed. They must enter this backlog first.

---

## 2.5 Existing Supabase MCP — KEEP AVAILABLE

**Status:** Already added.

**Decision:** Keep available but do not make Supabase a P0 dependency until persistence architecture is frozen.

If the MVP remains local-first with SQLite, Supabase should stay optional.

---

# 3. Study source code now — do not adopt as runtime dependencies yet

These repositories may save significant development time by showing how solved systems handle agent observation, routing, context, memory, and orchestration.

## 3.1 Coucou — P0 DEEP DIVE

**Why it matters:** Strong reference for observing and normalizing multiple local coding-agent lifecycles without directly rebuilding every agent UI.

Study:

- Claude Code hooks
- Gemini / Antigravity hooks
- Codex support
- canonical event normalization
- local Unix socket relay
- permission/approval events
- session lifecycle
- external observation of agents

Potential Project_Osari reuse:

`vendor hooks/events -> canonical AgentEvent -> Supervisor`

Candidate internal event vocabulary:

- SESSION_STARTED
- PROMPT_SUBMITTED
- TOOL_STARTED
- PERMISSION_REQUESTED
- TOOL_FINISHED
- AGENT_FINISHED
- AGENT_FAILED
- SESSION_ENDED

**Decision:** STUDY SOURCE NOW.

---

## 3.2 SuperBased Observer — P0 DEEP DIVE

**Why it matters:** Multi-tool session observation and normalization across many coding agents.

Study:

- agent adapters
- CLI launching
- session normalization
- SQLite/event persistence
- MCP exposure
- detection of installed agents
- terminal/session observation

Potential impact:

Could materially simplify:

- Agent Gateway
- Execution Observer
- Agent Registry
- Metrics
- canonical event model

**Decision:** STUDY SOURCE NOW.

---

## 3.3 Hermes Agent — P0/P1 DEEP DIVE

Study:

- tool registry
- toolsets
- terminal backends
- memory provider model
- skills
- subagents
- delegation
- approvals
- gateway architecture
- persistent conversations

Potential future inspiration:

`successful execution history -> reusable procedural skill`

**Decision:** STUDY SOURCE NOW. Do not use Hermes as the Project_Osari core.

---

## 3.4 Headroom — P0 CONTEXT RESEARCH

Study:

- MCP compression
- SharedContext
- cross-agent handoff compression
- retrieval of original content
- context statistics
- session telemetry

Potential Context Broker pipeline:

`Graphify relevance selection -> Headroom compression -> Agent`

**Decision:** STUDY NOW.

**Do not enable the traffic proxy yet.**

Later, during Context Broker validation, test the lightweight MCP path first.

---

## 3.5 Claude-Mem — P1 MEMORY RESEARCH

Study:

- lifecycle hooks
- asynchronous queue
- background worker
- SQLite/WAL
- FTS retrieval
- deduplication
- progressive disclosure
- graceful degradation

Potential Osari lesson:

Memory/observability features must be able to fail without breaking agent execution.

**Decision:** STUDY SOURCE NOW.

**Do not install/activate persistent memory yet.**

Reason: current project rules and architecture are still moving; we do not want temporary assumptions converted into long-lived memory.

---

## 3.6 OmniRoute — P1 ROUTING RESEARCH

Study:

- provider routing
- protocol translation
- capability routing
- quotas
- fallbacks
- provider health
- context compression
- retry/backoff patterns

Potential future use:

- subscription-aware routing
- capability-based agent assignment
- failover policy

**Decision:** STUDY SOURCE NOW. Do not make it a core dependency before M0.

---

## 3.7 Everything Claude Code (ECC) — STUDY SELECTIVELY

Study selected patterns only:

- multi-agent workflows
- planning
- memory
- hooks
- skill creation
- orchestration
- multi-model workflows

**Decision:** Do NOT install the full ECC bundle now.

Reason: high overlap with Superpowers, Ponytail, Project_Osari rules, and future custom skills.

Extract ideas, not the whole behavioral stack.

## 3.8 OpenCode — P1 executor-adapter research (new, 2026-10-17)

**Source:** https://github.com/anomalyco/opencode · https://opencode.ai/docs/

Study OpenCode as a **possible third executor**, not as ORCHESTOR's Director or replacement for Codex CLI / Claude Code:

- Client/server boundary and HTTP/OpenAPI integration.
- Session create/list/status/resume, asynchronous prompts, and cancellation/abort.
- Server-sent events (SSE) for runtime observation and reconnection.
- Diff access, permission-request handling, and provider capability discovery.
- Per-provider authentication, quota/availability limits, Mac Intel footprint, and cost/terms compliance.

**Decision:** STUDY SOURCE NOW; **POST-MVP SPIKE ONLY** after the RA reliability gates and baseline executor contract are closed. Never infer that a Plus/Pro subscription automatically authorizes an arbitrary third-party provider bridge. Do not install or authenticate OpenCode for this research step.

## 3.9 Claude Octopus — P1 orchestration-pattern research (new, 2026-10-17)

**Source:** https://github.com/nyldn/claude-octopus

Study the **nyldn/claude-octopus multimodel plugin**, not similarly named unrelated projects:

- Multi-provider capability/health routing and preflight checks.
- Independent adversarial review, disagreement surfacing, and council-style deliberation.
- Reaction engine for stalled agents, failed tests, failed CI, and pending approvals.
- Session and phase tracking, worktree boundaries, and handoff reports.
- Hooks, automatic provider invocation, local isolation claims, Mac support limits, and external-context exposure.

**Decision:** STUDY SOURCE NOW; **do not install it into ORCHESTOR's core**. Reuse independently validated *patterns*, not an overlapping authority stack. A model-vote threshold is advisory, never a substitute for deterministic tests or owner approval.

---

# 4. Enable after Architecture Freeze / during technical implementation

## 4.1 Ponytail — REVIEW TOOL

Use selectively for:

- YAGNI
- unnecessary abstractions
- complexity reduction
- security/code review
- performance review
- test review

**When:** After architecture freeze and during module completion.

**Do not run aggressive/ultra modes permanently.**

---

## 4.2 Headroom MCP — CONTEXT SPIKE

Enable the lightweight MCP version during the Context Broker benchmark.

Compare:

1. raw repository access
2. Graphify structural selection
3. Graphify + Headroom compression
4. Project_Osari Context Broker candidate

Measure:

- files selected
- estimated input tokens
- latency
- retrieval accuracy
- agent answer quality
- ability to recover original context

Do not enable the proxy until a separate review approves it.

---

## 4.3 Curated Agent Skills

Add only individual skills that solve a known gap.

Process:

`candidate skill -> SkillSpector -> source/license review -> overlap review -> project-scoped install`

Avoid wildcard/bulk skill installations.

---

# 5. Enable when frontend work starts

## 5.1 Playwright

Use for:

- E2E flows
- regression testing
- critical user journeys
- acceptance criteria
- automated UI validation

**Priority:** P0 once UI exists.

---

## 5.2 Chrome DevTools MCP

Use for:

- console debugging
- network inspection
- DOM/runtime debugging
- performance traces
- frontend diagnostics

**Priority:** P1 once UI exists.

Playwright answers: **Does the flow work?**

Chrome DevTools answers: **Why is it failing or slow?**

---

## 5.3 Vercel Labs skills

Recommended when React/frontend implementation begins:

- React best practices
- web interface/design guidelines
- relevant performance guidance

Do not install Next.js-specific skills if Project_Osari remains React/Vite.

---

## 5.4 Mobbin

Use as a reference library for real product interaction patterns.

Do not copy screens directly.

Use it to research:

- dashboards
- task flows
- activity feeds
- approvals
- developer tools
- project management
- audit views
- agent status/monitoring UX

---

## 5.5 Nielsen's 10 Usability Heuristics

Use as the formal UX review framework.

Every major UI milestone should be reviewed for:

1. Visibility of system status
2. Match between system and real world
3. User control and freedom
4. Consistency and standards
5. Error prevention
6. Recognition rather than recall
7. Flexibility and efficiency
8. Aesthetic/minimalist design
9. Error recognition/recovery
10. Help/documentation

Future output:

`docs/ux/HEURISTIC_AUDIT.md`

---

# 6. Enable only after a stable base exists

## 6.1 Claude-Mem

Potential uses:

- cross-session project memory
- retrieval of previous decisions
- durable execution history
- reduced repeated explanation

Activate only after:

- architecture is frozen
- authoritative project documents are stable
- memory behavior is benchmarked
- usage/quota implications are understood

---

## 6.2 Task Observer

Potential use:

Observe repeated workflows and propose new/improved skills.

Activate only after Project_Osari has stable custom skills.

Reason:

We do not want temporary workflows automatically promoted into permanent skills.

---

## 6.3 Custom Project_Osari Skills

Create after architecture stabilizes.

Candidates:

- `osari-phase-contract`
- `osari-independent-auditor`
- `osari-scope-gate`
- `osari-context-review`
- `osari-research-verifier`
- `osari-git-governance`
- `osari-architecture-review`

All custom skills should be versioned in the repository.

---

# 7. PRD plan

Before Phase 0 implementation, create:

`docs/product/PRD.md`

Use a proven PRD template as the starting structure, then adapt it to Project_Osari.

Required Project_Osari sections:

- Problem
- Product thesis
- Target users
- Jobs to be done
- Goals
- Non-goals
- Core workflow
- Supervisor responsibilities
- Phase Contract
- Worker/Auditor model
- Context optimization
- Git isolation/governance
- Security boundaries
- Subscription/provider constraints
- Success metrics
- Hackathon MVP
- M0 definition
- Demo scenario
- Risks
- Acceptance criteria
- Post-hackathon roadmap

The PRD must distinguish:

- **MVP / MUST**
- **P1 / SHOULD**
- **P2 / LATER**
- **POST-HACKATHON**

---

# 8. Current product-first rule

> **Status 2026-10-21:** items 1–6 and 8 exist and are approved through F7; item 7 (context baseline) exists as the phased context pack. The open work is proving them together in a real run (F8). The rule below still applies: nothing in sections 3–9 starts before F8 passes, **except** the sandbox research spike in section 13, which directly unblocks F8.

The project should prioritize:

1. M0 — One Phase, Two Agents, One Audit
2. Stable Supervisor core
3. Phase Contracts
4. Git/worktree isolation
5. Deterministic gates
6. Independent audit loop
7. Context baseline
8. Minimal usable dashboard

Only then expand.

Do not delay the product for:

- advanced memory
- semantic vector databases
- large plugin ecosystems
- excessive providers
- autonomous skill generation
- advanced visual polish
- cloud infrastructure
- enterprise features

---

# 9. Future improvement backlog

Every future idea must be appended here using this template:

## IDEA: <name>

**Date added:**  
**Source:**  
**Problem solved:**  
**Expected value:**  
**Depends on:**  
**Risk:** LOW / MEDIUM / HIGH  
**Priority:** P0 / P1 / P2 / POST-MVP  
**Decision:** RESEARCH / SPIKE / DEFER / REJECT / IMPLEMENT LATER  
**Evidence / links:**  
**Notes:**  

Do not implement an idea until its dependencies are complete and the current milestone is closed.


### Reference batch: Deska.dev — UX and agent-session patterns (2026-10-17)

**Adoption status:** POST-MVP / IMPLEMENT LATER. **Do not implement any of these eight ideas until the CLI-first MVP, the independent audit/repair loop and the RA delivery reliability gates are complete.** They are ideas inspired by Deska's publicly described UX, not Deska code to copy, not a commitment to integrate a third-party runtime. Maintain ORCHESTOR's own Director/Executor trust boundaries, disposable worktrees and human authorization gates.

| Order after MVP | Idea | Application in ORCHESTOR |
|---|---|---|
| High | Structured agent sessions | Render real normalized agent events instead of terminal text only. |
| High | Centralized inbox | Surface working, waiting for approval, auditing, and blocked tasks. |
| High | Session recovery | Reattach after closing and reopening the interface. |
| Medium | Visual worktree per task | Show task branch, file changes, tests and responsible agent. |
| Medium | Diff-linked comments | Attach audit findings and repair instructions to specific changes. |
| Later | Infinite canvas | Visual map of the full project workspace. |
| Later | Remote mobile access | Supervise the engine only after reliability and security are established. |
| Later | Voice assistant | Control selected actions by voice without shell commands. |

**Source:** https://deska.dev/ · https://deska.dev/docs · conceptual reference review, not independent performance verification.  
**Promotion gate:** each item requires a narrow proposal, measured value, a bounded spike, a security review, and explicit owner approval. Ranking High/Medium/Later is *within the post-MVP backlog*; none is P0 or a blocker for M0/MVP.

## IDEA: Structured agent sessions

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Terminal-only views make agent status, tool calls and audit evidence difficult to interpret.  
**Expected value:** Show real agent-tool actions, plans, errors, permission requests and evidence with stable identity and timestamps.  
**Depends on:** CLI integration tests; normalized event schema; stable provider adapters; real event receipts.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: High)  
**Decision:** RESEARCH (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Study event APIs and session lifecycle, not an undocumented Deska internal implementation.

## IDEA: Centralized multi-agent inbox

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Work, audit and approvals are scattered across terminal and chat views.  
**Expected value:** A single actionable queue: WORKING / WAITING_FOR_APPROVAL / AUDITING / BLOCKED / COMPLETED.  
**Depends on:** Reliable scheduler state machine; durable events; explicit operator action taxonomy.  
**Risk:** LOW  
**Priority:** POST-MVP (internal rank: High)  
**Decision:** IMPLEMENT LATER (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Status must be derived from persisted events, never simulated labels.

## IDEA: Session recovery after interface restart

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Closing or refreshing the UI can orphan supervision and lose user-visible context.  
**Expected value:** Reopen a workspace and resume observation without duplicate agent execution or duplicate prompts.  
**Depends on:** Stable run/session IDs; durable state transitions; reattachable SSE; exactly-once side-effect policy.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: High)  
**Decision:** SPIKE (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Separate UI reconnect from agent retry; restore authority only after proper authorization.

## IDEA: Visual worktree per task

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** The operator must correlate branches, changes, tests and providers manually.  
**Expected value:** Inspect the responsible agent, worktree, branch, diff and verification status in one view.  
**Depends on:** Task-to-worktree mapping; Git policy; scoped and isolated execution; deterministic test results.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: Medium)  
**Decision:** IMPLEMENT LATER (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Do not grant merge/push powers through presentation-layer actions.

## IDEA: Comments attached to Git diffs

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Audit feedback lacks precise file/line targeting during repair cycles.  
**Expected value:** Annotate exact changed lines and translate accepted comments into bounded repair requests.  
**Depends on:** Stable diff anchors; immutable commit SHAs; independent audit report schema.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: Medium)  
**Decision:** RESEARCH (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Do not convert raw comments or external content into executable authority.

## IDEA: Infinite project canvas

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Complex multi-agent workflows can be hard to understand across separate views.  
**Expected value:** Show code, plans, agents, tests and Git state as an optional zoomable project map.  
**Depends on:** Stable dashboard; accessible navigation; performance budget; existing workspace usability tests.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: Later)  
**Decision:** DEFER (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Evaluate keyboard navigation, readability, memory use and accessibility before adoption.

## IDEA: Remote supervision from mobile

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** The operator cannot review pending approvals when away from the workstation.  
**Expected value:** Read task state, inspect results and explicitly approve permitted actions from a mobile device.  
**Depends on:** MVP reliability; threat model; identity/authentication; encrypted transport; session authorization.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: Later)  
**Decision:** DEFER (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** No hidden remote shell or privilege escalation; no remote feature before security gates.

## IDEA: Voice-operated project assistant

**Date added:** 2026-10-17  
**Source:** Deska.dev UX reference and ORCHESTOR Director discussion.  
**Problem solved:** Operators must type commands for routine navigation and read-only status queries.  
**Expected value:** Navigate the workspace, ask about agent status and request allowed actions by voice.  
**Depends on:** Safe intent/action model; confirmation gate; reliable UX; privacy review.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: Later)  
**Decision:** DEFER (evaluate only after MVP).  
**Evidence / links:** https://deska.dev/ ; https://deska.dev/docs  
**Notes:** Voice requests never bypass approval requirements, especially for code changes.

### Reference batch: OpenCode + Claude Octopus + Superpowers (2026-10-17)

**Adoption status:** RESEARCH / IMPLEMENT LATER. This batch updates our research roadmap; it does **not** authorize code changes, new providers, plugins, auth flows, CLI installs, background services, external API charges, or modification of the current RA Bridge candidate. The immediate gate remains **repair and independently validate N05 against a real Chromium/Brave DOM, then prove the three RA deliveries in a disposable supervised environment**. N05 being identified in Chrome is a lesson about UI compatibility, not permission to bypass that gate.

| Internal order after MVP | Candidate capability | Primary reference | Concrete value | Adoption decision |
|---|---|---|---|---|
| High | OpenCode executor adapter | OpenCode | Stable session/status/SSE/diff/abort/permission contract without screen scraping | SPIKE after MVP |
| High | Separation of policy, method, executor, auditor | Combined architecture lesson | No skill or provider may become an implicit decision-maker | DESIGN / IMPLEMENT LATER |
| Medium | Provider-health preflight and safe routing | Claude Octopus | Visibility into auth, unavailable providers, capability and fallback without silent reassignment | RESEARCH |
| Medium | Structured adversarial review and failure reactions | Claude Octopus | Bounded recovery suggestions, review disagreements and escalations grounded in evidence | RESEARCH |
| Medium | Curated skill-to-phase quality profiles | Superpowers | TDD, debugging, code review and verification as measurable task gates | IMPLEMENT LATER (existing Superpowers use preserved) |

**Cross-references instead of duplicates:** OpenCode sessions enhance the existing **Structured agent sessions** and **Session recovery** ideas from Deska. Provider-health routing extends **OmniRoute** research. Curated Superpowers profiles extend section 2.1; **do not reinstall it**. Agent reactions are distinct from unlimited automatic retries. This batch does not supersede prior Deska entries.

**Sources and status:** These are research candidates derived from the discussion of the public repositories, not audited vendor code or verified local interoperability. At adoption time, pin a repository commit, check license, read the actual relevant files/hooks, build a disposable prototype, and record results here.

## IDEA: OpenCode adapter with durable sessions and observable execution

**Date added:** 2026-10-17  
**Source:** OpenCode: https://github.com/anomalyco/opencode ; https://opencode.ai/docs/  
**Problem solved:** Terminal automation and UI-driven workflows are fragile; ORCHESTOR needs a common way to observe, stop and resume different executors.  
**Expected value:** An optional third executor with real session IDs, live event stream, explicit abort, diff snapshots and permission-request mapping through ORCHESTOR's control plane.  
**Depends on:** Stable Codex/Claude adapter contract; persisted `run_id`/`session_id`; reproducible MVP; passing RA delivery gates; documented trust boundaries.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: High)  
**Decision:** SPIKE / IMPLEMENT LATER; no adoption now.  
**Evidence / links:** https://github.com/anomalyco/opencode ; https://opencode.ai/docs/server/  
**Notes:** Propose an `ExecutorAdapter` contract with `start`, `observe/stream`, `getStatus`, `getDiff`, `requestPermission`, `cancel` and `reattach` operations. Store provider-auth state as capability metadata only; never read or persist credentials in event logs. Distinguish SSE reconnect from rerunning a prompt. Test unexpected termination, failed consent, cross-repo path access, missing subscription entitlement, event order and cancellation. No uncontrolled provider/model fallback; no paid API requirement for MVP.

**Acceptance criteria for the later spike:** One disposable repository; synthetic tasks; unique durable IDs; operator-visible timeline; reproducible tests for session reattach and abort; authorization bound to task/worktree/commit and explicit scope; complete evidence captured without merging or pushing; measured memory/CPU impact on Intel Mac; separate license/ToS review.

## IDEA: Director policy separated from skills and executor implementations

**Date added:** 2026-10-17  
**Source:** ORCHESTOR synthesis from OpenCode, Claude Octopus, Superpowers and the RA audits.  
**Problem solved:** A third-party methodology, hook, routing plugin or vote could accidentally acquire the authority to approve transitions or integrate code.  
**Expected value:** Interchangeable executors and skills under one explicit permission/evidence contract and independent audit identity.  
**Depends on:** Stable phase contract; permission model; normalized events; immutable evidence records.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: High; keep existing MVP safety gates).  
**Decision:** DESIGN / IMPLEMENT LATER; preserve current governance now.  
**Evidence / links:** https://github.com/anomalyco/opencode ; https://github.com/nyldn/claude-octopus ; https://github.com/obra/superpowers  
**Notes:** Strict conceptual layering: `Director/policy -> phase-method/skills -> ExecutorAdapter -> deterministic verification + independent auditor -> Director decision`. Skills may request or recommend; only the authorized human/Director gate may permit protected actions. A report from any agent is untrusted until verified. No implicit merge, push, deploy, deletion, permission change or access to secrets.

**Acceptance criteria:** Every privileged transition has a scoped approval, evidence chain and independently checked disposition. Installing a skill or switching providers does not alter policy semantics. No duplicate authority across Octopus, OpenCode, ORCHESTOR and external hooks.

## IDEA: Provider-health preflight and controlled model routing

**Date added:** 2026-10-17  
**Source:** Claude Octopus routing/preflight patterns; related prior OmniRoute entry in section 3.6.  
**Problem solved:** Orchestration stalls when a CLI is logged out, unavailable, rate-limited or lacks a capability; ad hoc fallback obscures which agent actually ran.  
**Expected value:** Provider registry with capability discovery, explicit `READY / AUTH_REQUIRED / UNAVAILABLE / DEGRADED` states and a human-visible failover proposal.  
**Depends on:** Safe provider discovery, read-only health checks, allowed-tool registry, cost/terms review, stable executor adapter.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: Medium).  
**Decision:** RESEARCH / IMPLEMENT LATER.  
**Evidence / links:** https://github.com/nyldn/claude-octopus ; https://github.com/anomalyco/opencode  
**Notes:** Inspect Claude Octopus's actual routing and hook behavior before adapting anything. A provider switch must never change a locked plan, allowed repository, worktree, data boundary or model-cost policy. Preserve using Claude through its official CLI subject to applicable terms. Do not assume ChatGPT/Claude subscription access transfers to third-party OAuth or API providers.

**Acceptance criteria:** Simulate logout, missing binary, denied permission and quota failure; system fails closed, records why, never silently reassigns, and asks for explicit approval when the task contract changes.

## IDEA: Evidence-bound adversarial review and bounded failure reactions

**Date added:** 2026-10-17  
**Source:** Claude Octopus consensus/council and reaction-engine concepts, reinterpreted under ORCHESTOR policy.  
**Problem solved:** A reviewer and implementer can agree on a mistaken assumption, while repair loops can retry endlessly or mask inconsistent results.  
**Expected value:** Independent review roles, explicit disagreements, failed-test triage, bounded repair proposals and escalation when deterministic gates disagree with agents.  
**Depends on:** Immutable per-attempt artifacts, verifier isolation, stable retry budget, evidence and provenance policy.  
**Risk:** HIGH  
**Priority:** POST-MVP (internal rank: Medium).  
**Decision:** STUDY / IMPLEMENT LATER.  
**Evidence / links:** https://github.com/nyldn/claude-octopus  
**Notes:** A council's vote is not evidence that the code works. Require test reproduction and source inspection, preserve independent auditor context, and tag outputs as `AGENT_REPORTED` versus `VERIFIED`. Provide `REPAIR`, `BLOCK`, `CONTINUE`, `COMPLETE` recommendations but never execute destructive steps or retries without the applicable gate. Limit provider calls and loops for subscription-cost control.

**Acceptance criteria:** Inject stale reports, contradictory audits, dead CLI, failed CI and duplicate events. The system must preserve provenance, expose disagreement, enforce retry ceiling and request an operator decision on ambiguous or protected changes.

## IDEA: Superpowers skills mapped to ORCHESTOR phase contracts

**Date added:** 2026-10-17  
**Source:** https://github.com/obra/superpowers ; existing ACTIVE/P0 section 2.1.  
**Problem solved:** Coding agents follow inconsistent investigation, TDD, verification and review procedures across tasks.  
**Expected value:** Reusable, role-appropriate development profiles without duplicating or overriding the Director's authority.  
**Depends on:** Stable phase templates, existing skill audit workflow, scope/permission gate, baseline verification checks.  
**Risk:** MEDIUM  
**Priority:** POST-MVP (internal rank: Medium; **not a request to reinstall Superpowers**).  
**Decision:** IMPLEMENT LATER — selectively configure or adapt existing skills.  
**Evidence / links:** https://github.com/obra/superpowers  
**Notes:** Candidate skills: `systematic-debugging` for reproduction, `test-driven-development` for regression-before-fix, `verification-before-completion` for grounded PASS, `requesting-code-review` for handoff, and `using-git-worktrees` for disposable isolation. Follow SkillSpector/source/license/hook review and pin versions. Superpowers is a *method*, not an executor, independent auditor or permission authority. Never enable broad shell hooks, automatic merge/push or global installs without separate approval.

**Acceptance criteria:** On an isolated sample task, the implementer produces a failing reproducer, minimal fix, passing regression, clean scoped diff and evidence pack; a distinct auditor confirms the result. Added process overhead must be measured, not assumed beneficial.

**Promotion decision:** **No integration now.** After RA N05 is repaired and independently browser-verified, the 3 supervised disposable RA deliveries have passed, and the CLI-first MVP milestone is formally closed, select at most one candidate for a bounded experiment with explicit authorization. Record the exact commit/version, measured results, rollback path, security scan and final decision here.


---


## IDEA: ORCHESTOR Mode 2 — dual low-cost model gateways with Codex audit

**Date added:** 2026-10-18  
**Source:** User proposal: preserve the original ChatGPT Director experience while offering a second selectable operating mode with two separate Claude Code CLI profiles, FreeLLMAPI and OmniRoute, reviewed by Codex. Cross-reference section 3.6 OmniRoute and the existing provider-health routing idea; do not duplicate those components.  
**Problem solved:** A single ChatGPT-browser workflow or single agent/provider can create bottlenecks, limited quotas and manual handoffs; comparing two independently generated solutions is difficult without shared provenance and deterministic audit.  
**Expected value:** User-selectable execution strategies on the **same ORCHESTOR core**, with greater model choice and potentially lower cost. In Mode 2, two isolated coding-agent sessions produce separate changes, Codex compares/audits both, and the Bridge enforces gates before proposing any integration.  
**Depends on:** An operational supervised CLI-first MVP; stable Director/ExecutorAdapter/Auditor contracts; durable Outbox/Inbox/evidence; isolated worktrees and provider profiles; functioning authenticated CLI/gateway integrations; scoped operator approval; verified provider terms, cost and privacy.  
**Risk:** HIGH (third-party code exposure, provider/tool incompatibility, quota and billing uncertainty, common-mode failure, misleading auditor independence).  
**Priority:** POST-MVP (internal rank: High, but not a prerequisite for FULL_LOOP_001).  
**Decision:** RESEARCH / SPIKE / IMPLEMENT LATER. **Do not replace the original mode or install/connect gateways now.**  
**Evidence / links:** Existing OmniRoute research in section 3.6; FreeLLMAPI and OmniRoute vendor compatibility, effective model identity and free-tier claims require fresh verification during the spike.  

**Modes and architecture:**

- **Mode 1 — `GPT_DIRECTOR` (original, retained):** ChatGPT Director ↔ RA Bridge / supervised Brave extension ↔ ORCHESTOR scheduler, approvals and evidence ↔ authorized Codex/Claude agents. Preserve this as the reference full-loop milestone.
- **Mode 2 — `MULTI_LLM_DUAL` (optional):** ORCHESTOR local policy/scheduler distributes one sealed task to **CLI A → FreeLLMAPI** and **CLI B → OmniRoute**, each with a separately pinned provider/model and its own worktree, process, profile, budget, evidence and allowed paths. **Codex is the independent code auditor/comparator**, not the authority to bypass human approval. Director policy, audit gates and SQLite evidence remain shared with Mode 1. ChatGPT and browser extension are not required for this mode.
- **Potential hybrid mode later:** ChatGPT Director with dual gateway workers and Codex audit. Keep outside the first Mode 2 spike.

**Non-negotiable controls:** No claim of unlimited/free tokens or actual Claude-model inference merely because the frontend is Claude Code CLI; disclose actual gateway, upstream provider, model, quota and price per run. Verify the Claude Code compatibility surface (tools, edits, context, streaming, authentication, error handling), licensing and terms before any use. Do not silently rotate models/accounts, exceed limits or cross billing boundaries. Prevent data leakage to unapproved third parties. Require separate worktrees and independent acceptance tests; forbid agents from auditing their own outputs. Codex audit findings remain reports until deterministic checks and any necessary human GO validate them. Never merge, push, deploy, elevate permissions or reuse personal secrets implicitly.

**Acceptance criteria for later spike:** In two tiny disposable repos/tasks, demonstrate two genuinely separate CLI sessions with explicit pinned model/provider identities; sealed same-task input; scoped edits; durable evidence; Codex comparison of two diffs; tests independently reproduced; clear `PASS / BLOCK / AUTH_REQUIRED / QUOTA_EXHAUSTED / COST_NOT_APPROVED` outcomes; no fallback without human approval; log measured cost, time, reliability and model identity. If either gateway lacks stable compatible tooling or acceptable terms, remain with Mode 1. **Do not block the existing FULL_LOOP_001 pilot for this idea.**

---


# 10. Current near-term stack

## Active now

- Superpowers
- Graphify (project-scoped, non-strict)
- SkillSpector
- Claude Code Setup
- Supabase MCP available but not architectural dependency
- Project_Osari authoritative rules/docs

## Research now

- **Sandbox research spike (P0, unblocks F8 — see section 13):** Anthropic `sandbox-runtime` (srt), Codex's own Seatbelt policies, Chromium's `network.sb`, our profile versus all three
- OpenCode (source/API architecture only; potential post-MVP executor adapter)
- Claude Octopus `nyldn/claude-octopus` (source/patterns only; no runtime integration)
- Coucou
- SuperBased Observer
- Hermes Agent
- Headroom
- Claude-Mem
- OmniRoute
- ECC selected patterns
- Agent Orchestrator / OpenHands / Gas Town / AgentFlow from prior research

## Later during implementation

- Ponytail
- Headroom MCP benchmark
- curated Agent Skills

## Frontend stage

- Playwright
- Chrome DevTools MCP
- Vercel Labs React/web-interface skills
- Mobbin references
- Nielsen heuristic reviews

## Stable-base/post-MVP

- Strong isolation mode (Docker / Lima VM per agent) — section 13
- OpenCode adapter spike: session/status/SSE/abort/diff/permissions behind ORCHESTOR policy
- Claude Octopus-inspired provider preflight, adversarial review, bounded reactions (patterns only)
- Superpowers curated skill-to-phase profiles (existing tool; no duplicate install)
- Formal method/executor/policy separation in adapters and evidence gates
- Claude-Mem activation
- Task Observer
- custom self-improving skills
- advanced routing
- additional providers
- advanced semantic retrieval/vector DB if benchmarks justify it

---

# 11. Architecture harvest question

Before freezing Phase -1C, investigate:

> Which existing code or architectural patterns from Coucou, SuperBased Observer, Hermes, Claude-Mem, Headroom, Graphify, and OmniRoute can prevent Project_Osari from rebuilding Agent Gateway, canonical event normalization, observability, memory, context selection/compression, and routing from scratch?

For each repository classify specific components:

- REUSE
- WRAP
- ADAPT
- STUDY ONLY
- REJECT

Record exact relevant files/directories and immutable commit SHAs when possible.

---

# 12. Definition of success for this backlog

This document is successful if it prevents Project_Osari from becoming an uncontrolled collection of interesting tools.

The goal is not to use everything.

The goal is to:

**finish the product first, preserve good ideas, and adopt improvements only when the base is strong enough to benefit from them.**

**Research update (2026-10-17):** OpenCode, Claude Octopus and Superpowers are recorded for later evaluation; no installation, provider authentication, MVP scope expansion or implementation has been authorized by this update.

---

# 13. Lessons from the F8 real runs (2026-10-20 → 2026-10-21)

Each real attempt failed one stage later than the previous one, and each failure was caught by the engine without damage (1–3 invocations spent, no merge, no escape from the worktree). What the fakes and canaries did **not** catch:

| Attempt | Failure | Root cause | Fix |
|---|---|---|---|
| #1 | `claude phased-planning exited 1` | Claude CLI OAuth token revoked (401); engine showed a generic exit code | F8A: `PROVIDER_AUTH_FAILED` surfaced in UI and evidence |
| #2 | `PLAN_INVALID` | Objective statements of 351/305 chars; the validator allows 300 but the schema and prompt never said so | F8C: every validator limit mirrored into the schema + parity test |
| #3 | Codex exits in 0.4 s, `Operation not permitted` | Kernel log: `deny file-read-metadata …/worktrees`. **First time the real Codex CLI ran inside our Seatbelt profile** — all earlier real runs were unsandboxed; F2 was proven only with canaries | F8D: `allow file-read-metadata (literal siblingRoot)` + canary |
| #4 (a) | 401 again | Claude CLI session revoked a second time within a day | Re-login (operational) |
| #4 (b) | Codex runs 28 s, `workspace routing discovery failed` | Kernel log: 31× `deny network-outbound` with no destination; `curl` to chatgpt.com works inside the same profile (DNS + TCP 443 fine) | F8E in progress |

**Cross-cutting lessons**

1. **Canaries must exercise the real thing.** Synthetic probes (writes, `127.0.0.1` sockets, `--version`) passed while the real binary failed. Probe real DNS + HTTPS, and run the real binary's startup path, before spending invocations.
2. **Nobody upstream runs these CLIs inside an outer sandbox.** Codex's own Seatbelt policies (`codex-rs/sandboxing/src/seatbelt_base_policy.sbpl`, `seatbelt_network_policy.sbpl`) sandbox the *commands* Codex runs, not the Codex CLI process itself. Every permission the CLI needs has to be discovered by us.
3. **The kernel log is the source of truth.** `/usr/bin/log show --predicate 'eventMessage CONTAINS "deny"'` names the denied operation. Note: in zsh, `log` is a shell builtin — always call `/usr/bin/log`.
4. **Provider auth is fragile.** Two Claude CLI revocations in one day. A read-only auth check before each run would save invocations and confusion.

## IDEA: Real-world network and startup canaries

**Date added:** 2026-10-21  
**Source:** F8 attempts #3 and #4.  
**Problem solved:** Canaries passed while the real Codex binary could not start (#3) or reach its backend (#4); both were found only by spending real invocations.  
**Expected value:** Fail closed before any provider invocation when the sandbox would break the real CLI.  
**Depends on:** F8D profile; F8E diagnosis.  
**Risk:** LOW  
**Priority:** P0 (part of F8E)  
**Decision:** IMPLEMENT NOW (in F8E).  
**Evidence / links:** `ORCHESTOR_F8D/evidence/4b76e87d-…json`; `/tmp/orchestor-f8d/kernel-denial.log`.  
**Notes:** Resolve a real hostname and open TCP 443 from inside the profile (any HTTP status accepted, no credentials). Run a no-inference startup of the real CLI with a throwaway `CODEX_HOME` so it reaches the network handshake and fails on auth, not on the sandbox. Refuse with `IMPLEMENTER_CONTAINMENT_UNPROVEN` and 0 invocations otherwise.

## IDEA: Sandbox research spike — alternatives and references for agent containment

**Date added:** 2026-10-21  
**Source:** F8 attempts #3–#4; owner question "should we look for an alternative to the sandbox?"  
**Problem solved:** We discover the real CLIs' sandbox needs one denial at a time, each costing a real run. `sandbox-exec` is deprecated and undocumented by Apple.  
**Expected value:** Either a better-founded profile (fewer real-run surprises) or a maintained containment layer with domain-level network control.  
**Depends on:** Nothing — read-only research plus local probes without inference.  
**Risk:** LOW (research) / MEDIUM (adoption)  
**Priority:** P0 research, time-boxed to about half a day; adoption decided afterwards.  
**Decision:** SPIKE NOW (research only); IMPLEMENT LATER only with evidence.  
**Evidence / links:**
- Anthropic Sandbox Runtime (`srt`), research preview: https://github.com/anthropic-experimental/sandbox-runtime — `sandbox-exec` on macOS and bubblewrap on Linux; network only to a localhost proxy (HTTP + SOCKS5) that enforces a domain allowlist.
- Codex Seatbelt policies: https://github.com/openai/codex/tree/main/codex-rs/sandboxing/src — the network policy allows `system-socket` AF_SYSTEM and `mach-lookup` for `com.apple.networkd`, `com.apple.trustd.agent`, `SystemConfiguration.configd`/`DNSConfiguration`, `SecurityServer`, `ocspd`, `bsd.dirhelper`; based on Chromium's `network.sb`.
- Codex sandbox docs: https://developers.openai.com/codex/concepts/sandboxing ; reported macOS issue where `network_access = true` has no effect: https://github.com/openai/codex/issues/10390  

**Notes / questions for the spike:**
1. Diff our implementer profile against Codex's base + network policies and Chromium's `network.sb`. Which allowances are we missing, and which are safe?
2. Prototype: run the real Codex CLI (throwaway `CODEX_HOME`, no credentials) under `srt` with an allowlist (`chatgpt.com`, `api.openai.com`, `auth.openai.com`). Does it reach the auth handshake? Does Codex honor `HTTPS_PROXY` for WebSocket and HTTPS? Same question for Antigravity (`agy`) and the Claude CLI.
3. Compare our F2 guarantees (write scope, secret-read denial, sibling isolation, canaries) to what `srt` can express. Can our canaries run unchanged on top of it?
4. Codex's own `--sandbox workspace-write` is **not** a substitute: it allows reading secrets in `$HOME` and (per issue 10390) network control is unreliable on macOS.

**Acceptance for the spike:** a short report recommending one of KEEP_AND_PATCH (current profile + references), ADOPT_SRT (behind our canaries), or DEFER_TO_VM, with probe logs.

## IDEA: Automatic sandbox-denial capture in run evidence

**Date added:** 2026-10-21  
**Source:** F8 attempts #3–#4 (diagnosis required manual `log show` runs).  
**Problem solved:** A provider failing with a generic error (`exited 1`, `Operation not permitted`, `routing discovery failed`) hides that the kernel denied it.  
**Expected value:** Every failed implementer invocation attaches the kernel `deny` lines for its PID (deduplicated, paths sanitized) to the evidence, and the UI shows "blocked by sandbox: <operation>".  
**Depends on:** Stable provider PIDs in receipts; `/usr/bin/log` readable by the user account.  
**Risk:** LOW  
**Priority:** P1 (high value for debugging, not a blocker)  
**Decision:** IMPLEMENT LATER (after F8 passes).  
**Notes:** Read-only; bounded time window per invocation; never include file contents.

## IDEA: Provider auth preflight without inference (promotes "Provider-health preflight")

**Date added:** 2026-10-21  
**Source:** F8 attempts #1 and #4 (Claude CLI 401 twice in a day); extends the existing *Provider-health preflight and controlled model routing* idea.  
**Problem solved:** A revoked session is discovered only after a run starts and an invocation is spent.  
**Expected value:** A readiness state per provider (`READY / AUTH_REQUIRED / UNAVAILABLE`) shown before the operator sends an order.  
**Depends on:** A documented read-only status command per CLI (for example `claude auth status`); never reading or storing credentials.  
**Risk:** LOW  
**Priority:** P1  
**Decision:** IMPLEMENT LATER (small; candidate right after F8).  
**Notes:** Status checks must not consume model quota. If a CLI has no safe status command, show `UNKNOWN`, not `READY`.

## IDEA: Strong isolation mode (Docker or Lima VM per agent)

**Date added:** 2026-10-21  
**Source:** Owner question about Docker during F8; existing `infra/lima` work from M1.  
**Problem solved:** `sandbox-exec` is macOS-only, deprecated, undocumented, and needs per-tool discovery.  
**Expected value:** Stronger, portable isolation (own filesystem; Linux-native sandboxes; reproducible for judges or CI).  
**Depends on:** F8 passing on the current profile; the sandbox research spike result; a solution for Antigravity (macOS-pinned binary + Keychain session) and for CLI authentication inside containers; an egress proxy for domain allowlists.  
**Risk:** HIGH (rework of F2 containment and its tests; Antigravity may not run in Linux at all)  
**Priority:** POST-MVP  
**Decision:** DEFER — reconsider only if the spike recommends DEFER_TO_VM or Antigravity cannot be contained on macOS.  
**Notes:** Docker on macOS is itself a Linux VM; startup cost and memory matter for a live demo.

## IDEA: Worktree consolidation and commit hygiene

**Date added:** 2026-10-21  
**Source:** F-phase workflow (about 17 worktrees F0…F8D; all approved work uncommitted and chained by copying patches).  
**Problem solved:** Each new task re-applies a growing uncommitted diff (≈420 KB); a mistake in copying can silently drop work.  
**Expected value:** One committed baseline per approved milestone; new worktrees branch from a real commit.  
**Depends on:** Owner authorization to commit (never automatic).  
**Risk:** LOW  
**Priority:** P1 (process)  
**Decision:** IMPLEMENT when the owner approves — recommended right after F8E is approved.  
**Notes:** Commit to a dedicated branch, not `main`; no push without separate approval; keep the old worktrees until the commit is verified, then clean up.

## LESSON: FS1 — verified objectives blocked by a style-only audit finding

**Date added:** 2026-10-21  
**Source:** First real full-stack run, `0305c270` (engine G4 8bade41; report `ORCHESTOR_F8/fs1-report.md`).  
**What happened:** In phase `backend-api`, F10 install, F11B unix-socket tests (20/20) and all canaries worked, and all 5 objectives were VERIFIED. The auditor still returned REPAIR twice. Cycle 0 had a valid finding: a redundant `/api/productos/resumen` route. Cycle 1 was style only: imports placed after an export, which ES modules hoist anyway. With `max_repairs: 1` the run ended `AUDIT_NOT_PASSED` and phase 2 never started. Only 7 of 30 invocations were used.  
**Lessons:** (1) The auditor needs a severity rubric. Only `blocking` findings may trigger REPAIR; `advisory` findings are recorded but do not block. (2) The auditor does not review exhaustively in one pass; the import order was already present in cycle 0. (3) A single repair is too tight for multi-file phases.  
**Proposed fix:** Codex task. Add `severity` to the audit schema; the engine rejects a REPAIR verdict that has no blocking finding; the audit prompt focuses on mission objectives and asks for one complete pass. UI fixes: "Archivos: ninguno" on a candidate with 3 files, and "Pendiente" shown on a finished audit.  
**Priority:** P0 (blocks every multi-phase full-stack run).

## IDEA: Low-consumption agent mode for debugging runs

**Date added:** 2026-10-21  
**Source:** Owner request while debugging FS1: "configura todos los agentes al modo que menos consuma".  
**Finding:** Only Antigravity is configurable today (`ORCHESTOR_AGY_MODEL`, `ORCHESTOR_AGY_EFFORT`). Claude is launched with `--safe-mode` and no `--model` or `--effort`. Codex is launched with `--ignore-user-config`, so `$CODEX_HOME/config.toml` is ignored and there is no model or reasoning knob.  
**Proposed fix:** Validated, operator-set env vars `ORCHESTOR_CLAUDE_MODEL` / `ORCHESTOR_CLAUDE_EFFORT` (→ `--model`, `--effort`) and `ORCHESTOR_CODEX_MODEL` / `ORCHESTOR_CODEX_EFFORT` (→ `--model`, `-c model_reasoning_effort=…`), recorded in the evidence receipts. Pair them with a smaller debug policy (fewer invocations, `max_phases: 1`).  
**Risk:** LOW (argv only; values come from an allowlist, never from agents).  
**Priority:** P1.

---

# 14. MVP scope extension — Castor builds full-stack apps (owner decision 2026-10-21)

**Owner goal:** Castor should be able to build web applications at the level of Castor itself — React interfaces with real design quality, a Node API, a database and complex business logic — not only small pure modules.

**Starting point (F8, commit `07a19b9` on `orch/f8e-codex-network`):** a real 2-phase run is VERIFIED end to end, but the engine can only write `src/`, `tests/`, `workflows/` and `docs/`; tests run in a deny-default sandbox with no dependencies, no network and no services; nothing judges visual quality. The engine already accepts up to 6 phases and 60 invocations.

**Reference target:** "Laboratorio #2" (React + Router, Node/Express API, relational DB with transactions, metrics endpoint, n8n AI agent). If Castor can build one of its cases from an order, with the operator reviewing, the extension is done.

**Principles that do not change:** agents stay inside their OS sandbox; the engine (not the agent) installs, runs and verifies; every new capability gets canaries before any provider is invoked; nothing merges without the operator; each phase is audited like F0–F8.

| Phase | Capability | What it unlocks | Key safety point |
|---|---|---|---|
| **F9** | Configurable project layout | Write `backend/`, `frontend/`, `db/` etc. from the policy instead of fixed roots; plans up to 6 phases; budget scales with phases | Allowed roots come only from the operator policy; secrets paths still denied; `.env` never writable |
| **F10** | Engine-run dependency install | `npm ci` from a committed lockfile, run by the engine before tests, with `--ignore-scripts` and network only to the npm registry | Agents cannot install; new dependencies need operator approval; lockfile diff shown in evidence |
| **F11** | Real services in tests | Database tests with SQLite and PGlite (Postgres in-process, no server, no network), in-process HTTP tests of the API (status codes 400/404/409, transactions) | No external DB servers; every run uses a fresh throwaway DB |
| **F12** | Frontend verification | Build + component tests (Vitest/jsdom) + headless browser E2E (Playwright) against `localhost` only, with screenshots stored as evidence | Browser sandboxed; only loopback network |
| **F13** | Design quality | A design brief/tokens contract given to implementers; the Claude auditor reviews screenshots against the brief; automated accessibility checks (axe) | Visual approval stays human; the audit is a report, not an auto-approval |
| **F14** | External integrations | n8n/webhooks and third-party APIs built against contract mocks; real calls only with explicit operator approval | No credentials in the sandbox; exported workflows stripped of secrets |

**Cross-cutting upgrades** (inside the phases above): a planner that proposes layered plans (DB → API → UI → integration) with interface contracts between phases; larger context packs (API schemas, component lists); the sandbox-denial capture from section 13 so failures are diagnosable.

**Order and gating:** strictly F9 → F14, each audited and committed before the next. After F12 run a real build of a small full app; after F14 attempt the Laboratorio #2 reference target. Heavy phases go to Codex, light ones to Gravity, as usual.

**Realistic timeline:** about 1–2 audit cycles per phase → roughly 3–5 weeks for F9–F14 at the current pace, before the backend deadline (~January 2027). F13 (design) is the most uncertain; if time runs short, ship F9–F12 for the hackathon and keep F13–F14 as the follow-up.

**Status:** APPROVED BY OWNER as MVP scope (2026-10-21). F9 is next.
