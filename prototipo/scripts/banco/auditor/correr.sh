#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
exec bun scripts/banco/auditor/correr.ts "$@"
