use super::esquema::{ElementoCatalogo, RecomendacionSeguridad, RevisionSeguridad};

// Lista explícita del campo author de aitmpl. Se compara el nombre completo,
// sin inferir la identidad por la ruta, el repositorio ni coincidencias parciales.
pub fn autor_verificado(autor: Option<&str>) -> bool {
    matches!(
        autor
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "anthropic" | "openai" | "nvidia" | "microsoft" | "google" | "vercel" | "github"
    )
}

pub(super) fn bloqueado(el: &ElementoCatalogo) -> bool {
    el.skillspector
        .as_ref()
        .is_some_and(|rev| rev.recommendation == RecomendacionSeguridad::DoNotInstall)
        && !autor_verificado(el.author.as_deref())
}

pub fn revision(elemento: &ElementoCatalogo) -> Option<RevisionSeguridad> {
    revision_con_hallazgos(elemento, usize::MAX)
}

pub(super) fn revision_con_hallazgos(
    elemento: &ElementoCatalogo,
    limite: usize,
) -> Option<RevisionSeguridad> {
    let revision = elemento.skillspector.as_ref()?;
    let autor_verificado = revision.recommendation == RecomendacionSeguridad::DoNotInstall
        && autor_verificado(elemento.author.as_deref());
    Some(RevisionSeguridad {
        score: revision.score,
        severity: revision.severity.clone(),
        recommendation: if autor_verificado {
            RecomendacionSeguridad::Caution
        } else {
            revision.recommendation
        },
        issue_count: revision.issue_count,
        hallazgos: revision.hallazgos.iter().take(limite).cloned().collect(),
        autor_verificado,
    })
}

pub(super) fn revision_actual(data: &std::path::Path, id: &str) -> Option<RevisionSeguridad> {
    let cache = super::cache::leer_catalogo(data)?;
    let elemento = cache.catalogo.elementos.iter().find(|el| el.id == id)?;
    revision_con_hallazgos(elemento, 0)
}
