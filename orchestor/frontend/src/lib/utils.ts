import { clsx, type ClassValue } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

export const shortSha = (sha?: string | null, n = 12) => (sha ? sha.slice(0, n) : "—")
