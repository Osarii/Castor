use crate::{OpcionesInstalacion, ResultadoInstalacion, git};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Dependencia {
    pub nombre: String,
    pub version: String,
    #[serde(default)]
    pub desarrollo: bool,
}

pub fn validar_dependencias(deps: &[Dependencia]) -> Result<(), String> {
    if deps.len() > 300 { return Err("El plan supera 300 dependencias.".into()); }
    let mut nombres = BTreeSet::new();
    for d in deps {
        let segmento = |s: &str| !s.is_empty() && s.len() <= 214
            && s.as_bytes()[0].is_ascii_alphanumeric()
            && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-._".contains(&b));
        let nombre = if let Some(scope) = d.nombre.strip_prefix('@') {
            scope.split_once('/').is_some_and(|(a,b)| segmento(a) && segmento(b))
        } else { segmento(&d.nombre) };
        // Solo rangos numéricos de registro, nunca etiquetas ejecutables, URL o alias.
        let version = rango_valido(&d.version);
        if !nombre || !version || !nombres.insert(&d.nombre) {
            return Err(format!("Dependencia inválida: {} ({}). Usa un paquete de registro con versión o rango, sin URL, rutas ni scripts.", d.nombre, d.version));
        }
    }
    Ok(())
}

fn rango_valido(rango: &str) -> bool {
    if rango.is_empty() || rango.len() > 128 || rango.contains(['\n', '\r']) { return false; }
    rango.split("||").all(|alternativa| {
        let tokens: Vec<_> = alternativa.split_whitespace().collect();
        !tokens.is_empty() && tokens.iter().enumerate().all(|(i, t)| {
            if *t == "-" { return i > 0 && i + 1 < tokens.len(); }
            let t = t.trim_start_matches(['^', '~', '>', '<', '=']);
            let (base, resto) = t.split_once(['-', '+']).unwrap_or((t, ""));
            !base.is_empty() && base.split('.').all(|n| !n.is_empty() && (n == "*" || n == "x" || n == "X" || n.bytes().all(|b| b.is_ascii_digit())))
                && resto.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
        })
    })
}

/// Actualiza el manifiesto e instala en una sola transacción y un commit propio.
/// Sin dependencias ni manifiesto, conserva los proyectos que no usan gestor.
pub fn instalar_proyecto(repo: &Path, deps: &[Dependencia], opciones: &OpcionesInstalacion) -> Result<Option<ResultadoInstalacion>, String> {
    validar_dependencias(deps)?;
    let raiz = git::raiz_repo(repo)?;
    if !git::estado_cambios(&raiz)?.is_empty() { return Err("Guarda los cambios del proyecto antes de instalar dependencias.".into()); }
    let manifiesto = git::ruta_sin_enlaces(&raiz, "package.json")?;
    if deps.is_empty() && !manifiesto.exists() {
        return crate::planificar(&raiz)?.map(|p| crate::instalar(&raiz, &p, opciones)).transpose();
    }
    let anterior = fs::read(&manifiesto).ok();
    let mut valor: Value = match &anterior {
        Some(bytes) => serde_json::from_slice(bytes).map_err(|e| format!("package.json no es válido: {e}"))?,
        None => json!({"name":"quimera-app","version":"0.1.0","private":true,"type":"module","packageManager":"bun@1.3.0"}),
    };
    if !valor.is_object() { return Err("package.json debe ser un objeto.".into()); }
    for d in deps {
        let campo = if d.desarrollo { "devDependencies" } else { "dependencies" };
        let otro = if d.desarrollo { "dependencies" } else { "devDependencies" };
        if let Some(obj) = valor.get_mut(otro).and_then(Value::as_object_mut) { obj.remove(&d.nombre); }
        let obj = valor.as_object_mut().unwrap().entry(campo).or_insert(json!({}));
        obj.as_object_mut().ok_or("Las dependencias del manifiesto deben ser un objeto")?.insert(d.nombre.clone(), json!(d.version));
    }
    let scripts = valor.as_object_mut().unwrap().entry("scripts").or_insert(json!({}));
    let scripts = scripts.as_object_mut().ok_or("Los scripts del manifiesto deben ser un objeto")?;
    scripts.entry("test").or_insert(json!("bun test"));
    scripts.entry("quimera:dev").or_insert(json!("bun --bun arranque.ts"));
    if deps.iter().any(|d| d.nombre == "vite") {
        scripts.entry("dev").or_insert(json!("bun --bun ./node_modules/.bin/vite --host 127.0.0.1 --port ${PORT:-5173}"));
        scripts.entry("build").or_insert(json!("bun --bun ./node_modules/.bin/vite build"));
    } else if deps.iter().any(|d| d.nombre == "next") {
        scripts.entry("dev").or_insert(json!("bun --bun ./node_modules/.bin/next dev --hostname 127.0.0.1 --port ${PORT:-3000}"));
        scripts.entry("build").or_insert(json!("bun --bun ./node_modules/.bin/next build"));
    } else if anterior.is_none() {
        scripts.entry("dev").or_insert(json!("bun --watch src/index.ts"));
    }
    let bytes = serde_json::to_vec_pretty(&valor).map_err(|e| e.to_string())?;
    let resultado = (|| {
        fs::write(&manifiesto, bytes).map_err(|e| e.to_string())?;
        let plan = crate::planificar(&raiz)?.ok_or("No hay un gestor compatible para las dependencias del plan")?;
        crate::instalar_interno(&raiz, &plan, opciones, &["package.json".into()]).map(Some)
    })();
    if resultado.is_err() {
        git::revertir_cambios(&raiz, &git::estado_cambios(&raiz)?)?;
        match anterior { Some(bytes) => fs::write(manifiesto, bytes).map_err(|e| e.to_string())?, None => { let _ = fs::remove_file(manifiesto); } }
    }
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paquetes_del_plan_solo_admiten_registro() {
        for (nombre, version) in [("react", "^19.0.0"), ("@types/react", ">=18 <20"), ("zod", "3.24.1")] {
            validar_dependencias(&[Dependencia { nombre: nombre.into(), version: version.into(), desarrollo: false }]).unwrap();
        }
        for (nombre, version) in [("git+https://x", "1"), ("zod", "git+https://x"), ("zod", "file:../x"), ("zod", "1; touch x"), ("../x", "1"), ("zod", "https://x")] {
            assert!(validar_dependencias(&[Dependencia { nombre: nombre.into(), version: version.into(), desarrollo: false }]).is_err());
        }
    }

    #[test]
    fn scripts_base_de_vite_ejecutan_con_bun_sin_depender_de_node() {
        use crate::{ComandoInstalacion, EjecutorComando, SalidaComando};
        struct EjecutorLock;
        impl EjecutorComando for EjecutorLock {
            fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
                fs::write(c.repo.join("bun.lock"), "{}\n").map_err(|e| e.to_string())?;
                Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
            }
        }
        let repo = std::env::temp_dir().join(format!(
            "instalador-vite-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git").arg("-C").arg(&repo).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "init"]);
        let deps = [Dependencia { nombre: "vite".into(), version: "^7.0.0".into(), desarrollo: true }];
        instalar_proyecto(&repo, &deps, &OpcionesInstalacion::con_ejecutor(EjecutorLock)).unwrap();
        let pkg: Value = serde_json::from_slice(&fs::read(repo.join("package.json")).unwrap()).unwrap();
        assert_eq!(pkg["scripts"]["dev"], "bun --bun ./node_modules/.bin/vite --host 127.0.0.1 --port ${PORT:-5173}");
        assert_eq!(pkg["scripts"]["build"], "bun --bun ./node_modules/.bin/vite build");
        assert_eq!(pkg["scripts"]["test"], "bun test");
        assert_eq!(pkg["scripts"]["quimera:dev"], "bun --bun arranque.ts");
        let _ = fs::remove_dir_all(&repo);
    }
}
