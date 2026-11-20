use crate::{processes::SpawnGroupResult, providers::ResolvedBinary};

/// Only status is returned. Provider output can contain account information.
pub(crate) fn sesion(id: &str, binario: Option<&ResolvedBinary>) -> &'static str {
    let Some(path) = binario
        .filter(|binario| binario.available)
        .and_then(|binario| binario.path.as_ref())
    else {
        return "no_instalado";
    };
    if !cfg!(target_os = "macos") {
        return "no_comprobable";
    }
    let args: &[&str] = match id {
        "claude" => &["auth", "status", "--json"],
        "codex" => &["login", "status"],
        _ => return "no_comprobable",
    };
    let result = crate::processes::spawn_group(crate::processes::SpawnGroupOptions {
        executable: path.into(),
        cwd: std::env::temp_dir(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        env: crate::processes::minimal_env(&Default::default(), None),
        timeout_ms: 2000,
        output_limit: 8192,
        ..Default::default()
    });
    interpretar(id, &result)
}

fn interpretar(id: &str, result: &SpawnGroupResult) -> &'static str {
    if result.timed_out || result.output_overflow {
        return "no_comprobable";
    }
    if result.termination == "SPAWN_ERROR"
        || result
            .stderr
            .to_ascii_lowercase()
            .contains("permission denied")
    {
        return "error_de_ejecucion";
    }
    match id {
        "claude" => {
            match serde_json::from_str::<serde_json::Value>(&result.stdout)
                .ok()
                .and_then(|value| value["loggedIn"].as_bool())
            {
                Some(true) if result.ok => "sesion_activa",
                Some(false) => "sin_sesion",
                _ => "no_comprobable",
            }
        }
        "codex" => {
            let salida = format!("{}\n{}", result.stdout, result.stderr).to_ascii_lowercase();
            if salida
                .lines()
                .any(|linea| linea.trim().starts_with("not logged in"))
            {
                "sin_sesion"
            } else if result.ok
                && salida
                    .lines()
                    .any(|linea| linea.trim().starts_with("logged in"))
            {
                "sesion_activa"
            } else {
                "no_comprobable"
            }
        }
        _ => "no_comprobable",
    }
}
