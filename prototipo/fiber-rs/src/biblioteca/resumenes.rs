use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

#[derive(Deserialize)]
struct Entrada {
    resumen: String,
    grupo: String,
}

static RESUMENES: OnceLock<HashMap<String, Entrada>> = OnceLock::new();

fn categoria_grupo(categoria: &str) -> &'static str {
    match categoria.trim().to_ascii_lowercase().as_str() {
        "development"
        | "api-graphql"
        | "blockchain-web3"
        | "devtools"
        | "deepgraph"
        | "git"
        | "git-workflow"
        | "modernization"
        | "programming-languages"
        | "quality-gates"
        | "realtime"
        | "sentry"
        | "soft-eng-skills"
        | "game-development"
        | "testing" => "desarrollo",
        "creative-design" | "design" | "accessibility" | "ui-analysis" | "web-development"
        | "web-tools" | "appearance" | "media" | "video" | "audio" => "web-diseno",
        "analytics" | "database" | "web-data" | "web" | "pocketbase" => "datos",
        "ai-maestro" | "ai-research" | "ai-specialists" | "data-ai" | "deepresearch"
        | "mcp-dev-team" | "model" | "partnerships" | "hooks" => "ia",
        "scientific" | "science" | "research" | "deep-research-team" | "bioinformatics" => {
            "ciencia"
        }
        "security" | "authentication" | "permissions" | "analysis" => "seguridad",
        "devops"
        | "deployment"
        | "infrastructure"
        | "railway"
        | "azure"
        | "api"
        | "cloud"
        | "performance-testing"
        | "automation"
        | "environment"
        | "statusline" => "infraestructura",
        "productivity"
        | "document-processing"
        | "documentation"
        | "filesystem"
        | "google-workspace"
        | "obsidian-ops-team"
        | "ocr-extraction-team"
        | "workflow-automation"
        | "browser_automation"
        | "cleanup"
        | "utilities"
        | "global"
        | "mcp"
        | "integration" => "productividad",
        "business-marketing"
        | "career"
        | "curviate"
        | "enterprise-communication"
        | "marketing"
        | "open-banking-io"
        | "operations"
        | "finance" => "negocios",
        "doordash" | "sports" | "travel" | "agriculture" | "podcast-creator-team" => "otros",
        _ => "otros",
    }
}

pub(super) fn para_elemento<'a>(
    id: &str,
    categoria: &str,
    descripcion: &'a str,
) -> (&'a str, &'static str) {
    let resumenes = RESUMENES.get_or_init(|| {
        serde_json::from_slice(include_bytes!("resumenes.json"))
            .expect("resúmenes integrados válidos")
    });
    resumenes.get(id).map_or_else(
        || (descripcion, categoria_grupo(categoria)),
        |entrada| (entrada.resumen.as_str(), entrada.grupo.as_str()),
    )
}
