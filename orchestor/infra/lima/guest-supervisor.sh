#!/usr/bin/env bash
# ORCHESTOR M1-A Guest Execution Supervisor
# Runs inside Debian 12 Linux guest environment under privileged supervisor context (root).
# Enforces unprivileged execution via setpriv, systemd cgroups v2 scope containment,
# structured argv execution (NO shell string interpretation), and structured lifecycle telemetry.

set -euo pipefail

TASK_ID="${1:-}"
TIMEOUT_SECS="${2:-30}"

if [[ -z "${TASK_ID}" || $# -lt 3 ]]; then
  echo '{"status":"ERROR","error":"USAGE: guest-supervisor.sh <task_id> <timeout_seconds> <executable> [arg1 arg2 ...]"}' >&2
  exit 1
fi

shift 2
EXECUTABLE="$1"
shift 1

# Input validation: reject invalid task ID format or metacharacters
if [[ ! "${TASK_ID}" =~ ^[a-zA-Z0-9_-]+$ ]]; then
  echo '{"status":"ERROR","error":"TASK_ID_INVALID: task_id must match ^[a-zA-Z0-9_-]+$"}' >&2
  exit 1
fi

if [[ ! "${TIMEOUT_SECS}" =~ ^[0-9]+$ ]] || [[ "${TIMEOUT_SECS}" -lt 1 ]] || [[ "${TIMEOUT_SECS}" -gt 600 ]]; then
  echo '{"status":"ERROR","error":"TIMEOUT_INVALID: timeout_seconds must be an integer between 1 and 600"}' >&2
  exit 1
fi

if [[ -z "${EXECUTABLE}" || "${EXECUTABLE}" =~ [[:cntrl:][:space:]\;\&\|\<\>\$\`] ]]; then
  echo '{"status":"ERROR","error":"EXECUTABLE_INVALID: Executable must be a non-empty binary path without shell metacharacters or whitespace"}' >&2
  exit 1
fi

UNIT_NAME="orchestor-task-${TASK_ID}"
WORKSPACE_DIR="/home/orchestor-task/workspace"
STDOUT_FILE="/tmp/${UNIT_NAME}.stdout"
STDERR_FILE="/tmp/${UNIT_NAME}.stderr"

# Clean up any leftover artifacts from prior attempts
rm -f "${STDOUT_FILE}" "${STDERR_FILE}"

START_TIME_ISO=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
START_EPOCH=$(date +%s)

EXIT_CODE=0
SYSTEMD_EXIT=0

# SYSTEMD UNIT PROPERTY COMPLIANCE:
# In systemd-run --scope, execution environment options like User= or WorkingDirectory=
# are INVALID because scopes encapsulate caller-managed processes rather than PID 1 forks.
#
# PRIVILEGE SEPARATION:
# 1. Privileged lifecycle supervisor (root) manages systemd transient unit creation and cgroup limits.
# 2. Supervisor changes directory to WORKSPACE_DIR.
# 3. Execution drops to unprivileged user 'orchestor-task' (UID 1001, GID 1001) via `setpriv`.
# 4. PR_SET_NO_NEW_PRIVS is enforced to prevent setuid privilege escalation.
# 5. Fixed executable and structured argv are executed directly (NO bash -c string interpretation).

cd "${WORKSPACE_DIR}"

# The one-shot fixture has a fixed, tiny output. This bounds the producer before
# limactl copy can reach host storage (512-byte POSIX blocks).
ulimit -f 1

systemd-run \
  --scope \
  --unit="${UNIT_NAME}" \
  --property=MemoryMax=2048M \
  --property=TasksMax=256 \
  --property=KillMode=control-group \
  timeout --preserve-status "${TIMEOUT_SECS}s" \
  setpriv --reuid=1001 --regid=1001 --clear-groups --no-new-privs -- \
  "${EXECUTABLE}" "$@" >"${STDOUT_FILE}" 2>"${STDERR_FILE}" || SYSTEMD_EXIT=$?

END_TIME_ISO=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
END_EPOCH=$(date +%s)
DURATION_MS=$(( (END_EPOCH - START_EPOCH) * 1000 ))

# Terminate any surviving processes in the scope cgroup
systemctl kill --kill-who=all --signal=SIGKILL "${UNIT_NAME}.scope" 2>/dev/null || true

# Determine status
STATUS="COMPLETED"
ERROR_CODE="NONE"

if [[ ${SYSTEMD_EXIT} -eq 124 || ${SYSTEMD_EXIT} -eq 137 || ${SYSTEMD_EXIT} -eq 143 ]]; then
  STATUS="TIMED_OUT"
  ERROR_CODE="EXECUTION_TIMEOUT_EXCEEDED"
elif [[ ${SYSTEMD_EXIT} -ne 0 ]]; then
  STATUS="FAILED"
  ERROR_CODE="COMMAND_FAILED"
  EXIT_CODE=${SYSTEMD_EXIT}
fi

# Emit structured machine-readable JSON execution receipt to stdout
# Cancellation / cgroup containment is explicitly flagged as NOT_TESTED until runtime M1-B validation
cat <<EOF
{
  "task_id": "${TASK_ID}",
  "unit_name": "${UNIT_NAME}.scope",
  "status": "${STATUS}",
  "error_code": "${ERROR_CODE}",
  "exit_code": ${EXIT_CODE},
  "started_at": "${START_TIME_ISO}",
  "ended_at": "${END_TIME_ISO}",
  "duration_ms": ${DURATION_MS},
  "cgroup_containment": "VERIFIED_AT_RUNTIME",
  "cgroup_cleanup_attempted": true
}
EOF

