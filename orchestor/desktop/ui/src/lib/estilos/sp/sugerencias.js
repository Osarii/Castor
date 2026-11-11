/**
 * Distancia de Levenshtein para sugerencias de nombres similares.
 * @param {string} a
 * @param {string} b
 * @returns {number}
 */
export function levenshtein(a, b) {
  const m = a.length;
  const n = b.length;
  const dp = Array.from({ length: m + 1 }, () => new Array(n + 1).fill(0));
  for (let i = 0; i <= m; i++) dp[i][0] = i;
  for (let j = 0; j <= n; j++) dp[0][j] = j;
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      dp[i][j] = Math.min(
        dp[i - 1][j] + 1,
        dp[i][j - 1] + 1,
        dp[i - 1][j - 1] + cost
      );
    }
  }
  return dp[m][n];
}

/**
 * Sugiere identificadores similares cuando uno no existe.
 * @param {string} solicitado
 * @param {string[]} candidatos
 * @param {number} [limite=3]
 * @returns {string[]}
 */
export function sugerirCercanos(solicitado, candidatos, limite = 3) {
  const req = String(solicitado).toLowerCase();
  const calculados = candidatos
    .map((c) => ({ candidato: c, dist: levenshtein(req, c.toLowerCase()) }))
    .filter((item) => item.dist <= 2 || (item.dist <= 3 && item.candidato.toLowerCase().includes(req)))
    .sort((a, b) => a.dist - b.dist);

  return calculados.slice(0, limite).map((item) => item.candidato);
}

