export interface ProtectionStatus {
  engine: string;
  enabled: boolean;
  checked: number;
  adblock_blocked: number;
  policy_blocked: number;
  allowed: number;
  custom_rules: string;
  hosts: { host: string; reason: string; count: number }[];
}
export function protectionStatus(value: unknown): ProtectionStatus {
  const status = value as ProtectionStatus | null;
  if (
    !status ||
    typeof status.enabled !== "boolean" ||
    typeof status.engine !== "string" ||
    typeof status.custom_rules !== "string" ||
    !Array.isArray(status.hosts) ||
    ![
      status.checked,
      status.adblock_blocked,
      status.policy_blocked,
      status.allowed,
    ].every((n) => Number.isSafeInteger(n) && n >= 0)
  ) {
    throw new Error("El navegador no devolvió un estado de protección válido.");
  }
  return status;
}
