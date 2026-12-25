use super::*;
pub(crate) fn preparar_prueba_bun(
    repo: &Path,
    archivo: &str,
    cancelar: &AtomicBool,
) -> Result<(), String> {
    let proceso = Proceso::bun_archivo(repo, archivo).ok_or("Falta el programa de prueba real")?;
    let aislamiento = crate::isolation::aislamiento_nativo();
    Entorno {
        repo,
        cache_local: true,
        aislamiento: &*aislamiento,
        cancelar,
        tiempo_ms: 90_000,
        puertos: [0; 4],
    }
    .preparar(&proceso)
}
