use super::*;
use std::sync::OnceLock;

fn simple(argv: &[String], dir: &Path) -> bool {
    let partes: Vec<_> = argv.iter().map(String::as_str).collect();
    match partes.as_slice() {
        ["bun", "test"] => true,
        ["bun", "run", "test"]
        | ["bun", "--bun", "run", "test"]
        | ["npm", "test"]
        | ["npm", "run", "test"] => fs::read(dir.join("package.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .is_some_and(|v| {
                v.pointer("/scripts/test").and_then(|s| s.as_str()) == Some("bun test")
            }),
        _ => false,
    }
}

fn archivos(dir: &Path, base: &Path, lista: &mut Vec<String>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(tipo) = e.file_type() else { continue };
        let ruta = e.path();
        let nombre = e.file_name();
        let n = nombre.to_string_lossy();
        if tipo.is_dir() && !matches!(&*n, ".git" | "node_modules" | "target") {
            archivos(&ruta, base, lista);
        } else if tipo.is_file()
            && n.rsplit_once('.').is_some_and(|(s, ext)| {
                matches!(
                    ext,
                    "js" | "jsx" | "ts" | "tsx" | "mjs" | "mts" | "cjs" | "cts"
                ) && [".test", ".spec", "_test", "_spec"]
                    .iter()
                    .any(|fin| s.ends_with(fin))
            })
        {
            lista.push(
                ruta.strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
}

pub(super) fn preparar(argv: &[String], dir: &Path) -> Option<(usize, Vec<String>)> {
    static SOPORTE: OnceLock<bool> = OnceLock::new();
    let cores = std::thread::available_parallelism().ok()?.get();
    elegir(argv, dir, cores, || {
        *SOPORTE.get_or_init(|| {
            std::process::Command::new("bun")
                .args(["test", "--help"])
                .current_dir("/")
                .output()
                .is_ok_and(|s| s.status.success() && admite(&String::from_utf8_lossy(&s.stdout)))
        })
    })
}

fn elegir(
    argv: &[String],
    dir: &Path,
    cores: usize,
    soporte: impl FnOnce() -> bool,
) -> Option<(usize, Vec<String>)> {
    if cores <= 2 || !simple(argv, dir) {
        return None;
    }
    let mut lista = vec![];
    archivos(dir, dir, &mut lista);
    if lista.len() < 4 || !soporte() {
        return None;
    }
    Some(((cores / 2).clamp(2, 4), lista))
}

fn admite(ayuda: &str) -> bool {
    ayuda
        .split_whitespace()
        .any(|t| t == "--parallel" || t.starts_with("--parallel="))
}

pub(super) fn fallidos(texto: &str, lista: &[String]) -> Vec<String> {
    let mut actual = None;
    let mut rutas = vec![];
    for l in texto.lines().map(str::trim) {
        if l.starts_with("Unhandled error") || l.contains("error between tests") {
            return vec![];
        }
        if let Some(nombre) = l.strip_suffix(':').filter(|_| !l.starts_with("error:")) {
            actual = lista
                .iter()
                .find(|r| r.as_str() == nombre.trim_start_matches("./"));
        }
        if l.starts_with("(fail)") {
            let Some(r) = actual else { return vec![] };
            let filtro = format!("./{r}");
            if !rutas.contains(&filtro) {
                rutas.push(filtro)
            }
        }
    }
    rutas
}

#[test]
fn bun_paralelo() {
    assert!(simple(&["bun".into(), "test".into()], Path::new(".")));
    for op in [
        "--parallel",
        "--shard",
        "--only",
        "--bail",
        "--concurrent",
        "a.ts",
    ] {
        assert!(!simple(
            &["bun".into(), "test".into(), op.into()],
            Path::new(".")
        ));
    }
    let tmp = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&tmp).unwrap();
    fs::write(
        tmp.join("package.json"),
        r#"{"scripts":{"test":"bun test"}}"#,
    )
    .unwrap();
    let comando = ["bun".into(), "run".into(), "test".into()];
    for n in 0..3 {
        fs::write(tmp.join(format!("{n}.test.ts")), "").unwrap()
    }
    assert!(elegir(&comando, &tmp, 8, || panic!()).is_none());
    fs::write(tmp.join("cuarto.spec.js"), "").unwrap();
    assert!(elegir(&comando, &tmp, 2, || panic!()).is_none());
    assert!(elegir(&comando, &tmp, 8, || false).is_none());
    assert_eq!(elegir(&comando, &tmp, 16, || true).unwrap().0, 4);
    fs::remove_dir_all(tmp).unwrap();
    assert!(!admite("--parallel-delay"));
    assert!(admite("--parallel=N"));
    assert_eq!(
        fallidos("a.test.ts:\n(fail) x", &["a.test.ts".into()]),
        ["./a.test.ts"]
    );
    assert_eq!(
        parsear_conteo_pruebas(" 118 pass\n 0 fail\n1 passed; 2 failed;"),
        Some((118, 0))
    );
}

use crate::isolation::SalidaAislada;
pub(super) fn correr(
    sol: &mut SolicitudAislada,
    paralelo: Option<(usize, Vec<String>)>,
    ejecutar: impl Fn(&SolicitudAislada) -> Result<SalidaAislada, String>,
) -> Result<(SalidaAislada, &'static str), String> {
    let Some((n, lista)) = paralelo else {
        return Ok((ejecutar(sol)?, ""));
    };
    sol.args.push(format!("--parallel={n}"));
    let primera = ejecutar(sol)?;
    if primera.exit_code <= 0 {
        return Ok((primera, ""));
    }
    sol.args.truncate(1);
    sol.args.extend(fallidos(
        &format!("{}\n{}", primera.stdout, primera.stderr),
        &lista,
    ));
    Ok((
        ejecutar(sol)?,
        "Se repitió en secuencia por una falla en paralelo.\n",
    ))
}

#[test]
fn reintentos_bun() {
    for codigo in [Ok(0), Ok(1), Err("CANCELLED"), Err("TIMEOUT")] {
        let mut sol = SolicitudAislada {
            programa: "bun".into(),
            args: vec!["test".into()],
            cwd: ".".into(),
            lectura_rx: vec![],
            escritura_rw: vec![],
            denegadas: vec![],
            permitir_red: false,
            modo: ModoAislamiento::Pruebas,
            limpiar_descendientes: true,
            permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None,
            silence_timeout_ms: None,
        };
        let veces = std::cell::Cell::new(0);
        let res = correr(
            &mut sol,
            Some((2, vec!["a.test.ts".into(), "b.test.ts".into()])),
            |s| {
                veces.set(veces.get() + 1);
                let exit_code = if veces.get() == 1 {
                    assert_eq!(s.args, ["test", "--parallel=2"]);
                    codigo.map(|_| 1).map_err(str::to_string)?
                } else {
                    assert_eq!(s.args, ["test", "./a.test.ts"]);
                    codigo.unwrap()
                };
                Ok(SalidaAislada {
                    exit_code,
                    stdout: String::new(),
                    stderr: "a.test.ts:\nerror: expect(x)\n(fail) caso".into(),
                })
            },
        );
        assert_eq!(veces.get(), if codigo.is_ok() { 2 } else { 1 });
        assert_eq!(res.map(|v| v.0.exit_code), codigo.map_err(str::to_string));
    }
}
