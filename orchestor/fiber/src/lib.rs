pub mod contracts;
pub mod dag;
pub mod experiment;
pub mod safe_git;
pub mod scheduler;
pub mod scope_audit;
pub mod worktrees;

pub use contracts::{
    approval_hash, canonical_json, check_manifest_runtime_conflicts, default_test_contract,
    invocation_budget, is_git_sha, isolated_test_contract, normalize_objective, overlaps,
    parse_manifest_test_command, plan_hash, plan_hash_value, receipt_hash, s0_from_manifest,
    safe_path, sha256_hex, valid_mission_path, validate_manifest, validate_plan,
    validate_plan_struct, validate_s0_assignments, ContractError, Plan, PlanTask, ProviderBudget,
    ProviderSpec, S0Assignment, S0Contract, S0Limits, TestContract, E2E_MANIFEST_SCHEMA,
    MAX_REPAIRS, MISSION_IMPLEMENTERS, MISSION_ROOTS, MISSION_SCHEMA, PLAN_SCHEMA, PROTECTED_PATHS,
    STATE_SCHEMA,
};
pub use dag::{next_ready, next_ready_value, validate_dag, validate_dag_value};
pub use experiment::{
    apply_mutation, experiment_from_env, experiment_from_process_env, experiment_sha256,
    parse_mutation, ExperimentConfig, ExperimentError, ExperimentMutation, MUTATION_EXPECTATIONS,
    MUTATION_KINDS,
};
pub use safe_git::{
    assert_same_pin, create_safe_git, create_safe_git_with_config, registered_worktree_identity,
    repository_identity, repository_identity_from, restore_worktree_identity, serialize_identity,
    verify_identity, worktree_identity, GitIdentity, GitRunOptions, IdentityKind, ProtectedFilePin,
    SafeGit, SafeGitConfig, SafeGitError, SerializedIdentity, ALLOWED_SUBCOMMANDS, GIT_BINARY,
    GIT_CONFIG_OVERRIDES, GIT_ENV,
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
pub use worktrees::{
    agent_worktree_name, assert_disposable_repository, assert_state_file, candidate_worktree_name,
    cleanup_agent_worktree, cleanup_worktree, head_sha, head_sha_from_identity, is_valid_task_id,
    provision_agent_worktree, provision_worktree, restore_pinned_worktree, DisposableRepoOptions,
    ProvisionWorktreeOptions, ProvisionedWorktree, StateFileOptions, VerifiedDisposableRepo,
    WorktreeError,
};
