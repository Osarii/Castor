mod objetivo_proveedores;
pub mod objetivo_validacion;
mod objetivo_reversion;
mod misiones_activas;
mod objetivo_division;
mod objetivo_reinicio;
pub mod objetivo_horario;
mod objetivo_resultado;
pub mod autonomia;
pub mod objetivos;
pub mod objetivos_store;
pub mod avisos;
pub mod backend;
pub mod castor;
pub mod config;
pub mod contracts;
pub mod dag;
pub mod execution_coordinator;
pub mod experiment;
pub mod live_projects;
pub mod live_runner;
pub mod mission;
pub mod platform;
pub mod processes;
pub mod providers;
pub mod real_backend;
pub mod safe_git;
pub mod sandbox;
pub mod scheduler;
pub mod scope_audit;
pub mod server;
pub mod templates;
pub mod trusted_runner;
pub mod uso;
pub mod worktrees;

pub use backend::{
    consultar_salud_castor, ArchivoCandidato, AsignacionS0, AuditoriaCiclo, BackendError,
    CandidatoCiclo, CasoCastorEvaluado, CicloMision, ConfiguracionUsuario, ConsultaCastor,
    DetalleMision, EstadoCastor, EstadoMotor, EstadoPc, EstadoServicioPc, EstadoServicios,
    EventoMision, FiberBackend, HallazgoAuditoria, InfoCastorMision, MockFiberBackend,
    PresupuestoS0, ReciboInvocacion, ResultadoPruebaConexion, ResultadoPruebasCiclo,
    ResultadoValidacionManifiesto, ResumenManifiestoS0, ResumenMision, ResumenProyecto, UsoTokens,
    VeredictoMision,
};
pub use config::{
    default_data_dir, guardar_configuracion, leer_configuracion, resolver_castor_url,
    resolver_ollama_url, resolver_ruta_config, validar_url_ollama, WeirConfig,
};
pub use real_backend::RealFiberBackend;

pub use castor::{
    castor_guide, consult_castor, consult_castor_with_client, error_subjects,
    extract_error_signature, fiber_castor_from_env, fiber_castor_from_process_env,
    identity_mismatch, mask_quoted_names, normalize_error_line, rerank_document,
    run_mutaciones_check, CastorCase, CastorConfig, CastorConfigError, CastorLatency, CastorRecord,
    CastorResult, CastorSignatureRecord, CastorSolution, HttpCastorBridge, MutacionCastorInfo,
    MutacionCheckRow, MutacionesCheckResult, FIBER_CASTOR_DEFAULT_K, FIBER_CASTOR_DEFAULT_MARGIN,
    FIBER_CASTOR_DEFAULT_MAX, FIBER_CASTOR_DEFAULT_THRESHOLD, FIBER_CASTOR_DEFAULT_TIMEOUT_MS,
    FIBER_CASTOR_DEFAULT_URL, TOOL_PHRASES,
};
pub use contracts::{
    approval_hash, canonical_json, check_manifest_runtime_conflicts, default_test_contract,
    invocation_budget, is_git_sha, isolated_test_contract, normalize_objective, overlaps,
    parse_manifest_test_command, plan_hash, plan_hash_value, receipt_hash, s0_from_manifest,
    safe_path, sha256_hex, valid_context_path, valid_mission_path, validate_context_file_paths,
    validate_context_files, validate_manifest, validate_plan, validate_plan_struct,
    validate_s0_assignments, ContractError, Plan, PlanTask, ProviderBudget, ProviderSpec,
    S0Assignment, S0Contract, S0Limits, TemplateS0, TestContract, CONTEXT_FILE_ROOTS,
    E2E_MANIFEST_SCHEMA, MAX_CONTEXT_FILES, MAX_CONTEXT_TOTAL_BYTES, MAX_REPAIRS,
    MISSION_IMPLEMENTERS, MISSION_ROOTS, MISSION_SCHEMA, PLAN_SCHEMA, PROTECTED_PATHS,
    STATE_SCHEMA,
};
pub use dag::{next_ready, next_ready_value, validate_dag, validate_dag_value};
pub use execution_coordinator::{
    CoordinatorEvent, CoordinatorState, ExecutionAuthorization, ExecutionCoordinator,
    ExecutionCoordinatorOptions, IsolationStatus, RunnerDispatchInput, RunnerDispatchOutput,
};
pub use experiment::{
    apply_mutation, experiment_from_env, experiment_from_process_env, experiment_sha256,
    parse_mutation, ExperimentConfig, ExperimentError, ExperimentMutation, MUTATION_EXPECTATIONS,
    MUTATION_KINDS,
};
pub use live_projects::{LiveProject, LiveProjects, ProjectEntry};
pub use live_runner::{
    AuditReceipt, CandidateFingerprint, CandidateReport, CastorBridge, CastorConsultation,
    DryRunPlan, LiveRunner, LiveRunnerConfig, NoopCastorBridge, ProviderModelConfig,
    ProviderTimeoutConfig, RepairReceipt, RunEvent, RunEvidence, RunnerRefusal, StartRunInput,
    TestRunReceipt, MISSION_TIMEOUT_MS,
};
pub use mission::{
    acceptance_instruction, audit_schema, auditor_prompt, extract_json_object,
    extract_json_object_with_shape, format_context_files_block, implementer_prompt,
    isolatable_test_contract, manifest_sha256, mission_verdict, parse_audit_verdict,
    parse_supervisor_plan, repair_prompt, route_repairs, single_test_contract, supervisor_example,
    supervisor_prompt, supervisor_schema, AuditFinding, AuditTestSummary, AuditVerdict,
    ContextFileContent, MissionVerdictInput, MissionVerdictOutcome, ParsedSupervisorPlan,
    ProviderModelMap, RepairRouting, SupervisorPromptOptions, SupervisorRawPlan, SupervisorTask,
    AUDIT_VERDICTS,
};
pub use processes::{
    agy_child_env, base_env, bounded_output, detect_leaked_descendants, is_process_group_alive,
    kill_pids, leaked_descendants, minimal_env, now_epoch_ms, now_iso8601, run_command,
    signal_name, signal_process_group, spawn_group, test_sandbox_env, validate_broker_cwd,
    validate_worktree_cwd, ActivePidSet, BrokerOptions, BrokerResult, ChunkCallback, ProcessError,
    SpawnGroupOptions, SpawnGroupResult, AGY_ALLOWED_ENV_KEYS, BROKER_DEFAULT_TIMEOUT_MS,
    BROKER_MAX_OUTPUT_BYTES, KILL_GRACE_MS, OUTPUT_LIMIT, PIPE_DRAIN_TIMEOUT_MS, SAFE_ENV_KEYS,
    TERMINATION_CONFIRM_MS,
};
pub use providers::{
    build_agy_argv, build_claude_implementer_argv, build_claude_read_only_argv,
    build_codex_implementer_argv, claude_final_text, default_provider_descriptors, diagnostic_text,
    file_sha256, is_executable_file, pin_agy_binary, provider_usage, resolve_executable,
    validate_proposal, verify_agy_binary, AgyArgsOptions, AgyStateCallback, AgyStreamParser,
    AgyStreamSummary, ClaudeImplementerArgsOptions, ClaudeReadOnlyArgsOptions,
    CodexImplementerArgsOptions, InvocationReceipt, PinnedBinary, ProviderError, ProviderUsage,
    ResolvedBinary, ValidatedProposal, VerifiedBinary, AGY_DEFAULT_CLI_PATH, PROPOSAL_SCHEMA,
};
pub use safe_git::{
    assert_same_pin, create_safe_git, create_safe_git_with_config, registered_worktree_identity,
    repository_identity, repository_identity_from, restore_worktree_identity, serialize_identity,
    verify_identity, worktree_identity, GitIdentity, GitRunOptions, IdentityKind, ProtectedFilePin,
    SafeGit, SafeGitConfig, SafeGitError, SerializedIdentity, ALLOWED_SUBCOMMANDS, GIT_BINARY,
    GIT_CONFIG_OVERRIDES, GIT_ENV,
};
pub use sandbox::{
    build_agy_sandbox_profile, build_claude_read_only_profile, build_test_sandbox_profile,
    credential_probe, escape_seatbelt_string, realpath_or_resolve, test_canary_expected,
    test_canary_script, user_cache_dir, AgySandboxOptions, ClaudeReadOnlySandboxOptions,
    CredentialProbe, MacOsSeatbeltSandbox, SandboxBackend, SandboxProfile, TestCanaryExpectations,
    TestSandboxOptions, WrappedSandboxCommand, SANDBOX_EXEC_BINARY,
};
pub use scheduler::{
    approved_execution_identity, DagScheduler, DispatchError, DispatchRequest, DispatchResult,
    JournalRecord, PlanApproval, SchedulerError, SchedulerEvent, SchedulerOptions, SchedulerState,
    TaskApproval, TaskDispatcher, TaskRuntimeState, VerificationOutcome, SCHEDULER_SCHEMA,
};
pub use scope_audit::{
    assert_scope_clean, audit_worktree_scope, scope_allows, ScopeAuditError, ScopeAuditLimits,
    ScopeAuditOptions, ScopeAuditReport, ScopeChange, ScopeViolation, SCOPE_AUDIT_SCHEMA,
    VIOLATION_CODES,
};
pub use templates::{
    load_template_zip, render_template, rendered_template_files, template_prompt, validate_html,
    Template, TemplateField, TEMPLATE_MAX_BYTES,
};
pub use trusted_runner::{
    TrustedDispatchRequest, TrustedDispatchResult, TrustedRunnerDispatcher, TrustedRunnerOptions,
    TrustedTaskSpec, DEFAULT_GRACE_MS, DEFAULT_MAX_OUTPUT_BYTES, DEFAULT_TIMEOUT_MS,
};
pub use worktrees::{
    agent_worktree_name, assert_disposable_repository, assert_state_file, candidate_worktree_name,
    cleanup_agent_worktree, cleanup_worktree, head_sha, head_sha_from_identity, is_valid_task_id,
    provision_agent_worktree, provision_worktree, restore_pinned_worktree, DisposableRepoOptions,
    ProvisionWorktreeOptions, ProvisionedWorktree, StateFileOptions, VerifiedDisposableRepo,
    WorktreeError,
};
