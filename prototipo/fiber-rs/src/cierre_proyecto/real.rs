use super::*;
use crate::isolation::{ModoAislamiento, SolicitudAislada, aislamiento_nativo};
use crate::safe_git::git_seguro;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const CONFIG: &str = "quimera.prueba-real.json";
const LOCAL: &str = "quimera.prueba-real.local.json";
pub(super) const PREFIJO: &str = "Prueba real: ";
type Valores = BTreeMap<String, f64>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    comando: Vec<String>,
    minutos: u64,
    metricas: BTreeMap<String, Regla>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Local {
    datos: PathBuf,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mejor {
    Mayor,
    Menor,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Regla {
    mejor: Mejor,
    limite: Option<f64>,
    #[serde(default)]
    tolerancia: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Informe {
    metricas: Valores,
    detalle: Option<String>,
}
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Resultado {
    pub commit: String,
    pub fecha: String,
    pub antes: Valores,
    pub ahora: Valores,
    pub detalle: Option<String>,
    pub aviso: Option<String>,
    pub error: Option<String>,
    pub regresion: bool,
}

impl Resultado {
    fn evaluar(&mut self, c: &Config, informe: Informe) -> Result<(), String> {
        self.ahora = informe.metricas;
        self.ahora
            .retain(|nombre, _| c.metricas.contains_key(nombre));
        self.detalle = informe.detalle.map(|s| crate::secretos::redactar(&s));
        for nombre in c.metricas.keys() {
            if !self.ahora.contains_key(nombre) {
                return Err(format!("Falta la métrica {nombre}"));
            }
        }
        for (nombre, r) in &c.metricas {
            let nuevo = self.ahora[nombre];
            let anterior = self.antes.get(nombre).copied();
            let peor = |base: f64| match r.mejor {
                Mejor::Mayor => base - nuevo,
                Mejor::Menor => nuevo - base,
            };
            if r.limite.is_some_and(|l| peor(l) > 0.)
                || anterior.is_some_and(|a| peor(a) > a.abs() * (r.tolerancia / 100.))
            {
                self.regresion = true;
                return Err(format!(
                    "{PREFIJO}{nombre}, antes {}, ahora {nuevo}, límite {}, tolerancia {}%",
                    valor(anterior),
                    valor(r.limite),
                    r.tolerancia
                ));
            }
        }
        Ok(())
    }

    pub(super) fn tabla(&self) -> String {
        let mut s = "\n\n## Prueba con datos reales\n".to_string();
        if self.antes.is_empty() && self.error.is_none() {
            s.push_str("\nPrimera medición buena, queda como referencia.\n")
        }
        if let Some(a) = &self.aviso {
            s.push_str(&format!("\n{a}\n"))
        }
        s.push_str("\n| Métrica | Antes | Ahora |\n|---|---:|---:|");
        for (n, v) in &self.ahora {
            s.push_str(&format!(
                "\n| {n} | {} | {v} |",
                valor(self.antes.get(n).copied())
            ));
        }
        for t in [&self.detalle, &self.error].into_iter().flatten() {
            s.push_str(&format!("\n\n{t}"))
        }
        s
    }
}
fn valor(n: Option<f64>) -> String {
    n.map(|v| v.to_string()).unwrap_or_else(|| "—".into())
}

fn leer_json<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, String> {
    if !p.is_file() {
        return Err(format!("Falta el archivo {}", p.display()));
    }
    let archivo = fs::File::open(p).map_err(|e| e.to_string())?;
    if !archivo
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 1_000_000)
    {
        return Err("Se esperaba un archivo de hasta 1 MB".into());
    }
    serde_json::from_reader(archivo).map_err(|e| format!("{}: {e}", p.display()))
}

pub(super) fn datos(repo: &Path, r: &mut Resultado) -> Result<Option<PathBuf>, String> {
    if !repo.join(LOCAL).try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    if !git_seguro(repo, &["ls-files", "--", LOCAL])?.is_empty()
        || git_seguro(
            repo,
            &[
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "--",
                LOCAL,
            ],
        )?
        .is_empty()
    {
        r.aviso = Some(format!("Se omitió {LOCAL} porque Git no lo ignora."));
        return Ok(None);
    }
    let local: Local = leer_json(&crate::scope_audit::ruta_sin_enlaces(repo, LOCAL)?)?;
    if !local.datos.is_absolute() {
        return Err("datos requiere una ruta absoluta".into());
    }
    let ruta = local
        .datos
        .canonicalize()
        .map_err(|e| format!("Faltan los datos locales: {e}"))?;
    Ok(Some(ruta))
}

pub(super) type Lanzar =
    fn(&SolicitudAislada, &AtomicBool) -> Result<crate::isolation::SalidaAislada, String>;

pub(super) fn lanzar(
    sol: &SolicitudAislada,
    cancelar: &AtomicBool,
) -> Result<crate::isolation::SalidaAislada, String> {
    let aislamiento = aislamiento_nativo();
    if aislamiento.nombre() != "macos-sandbox-exec" {
        return Err("Falta aislamiento local".into());
    }
    aislamiento.ejecutar_cancelable(sol, cancelar)
}

fn ejecutar(
    correr: Lanzar,
    repo: &Path,
    p: &ProyectoCierre,
    r: &mut Resultado,
    cancelar: &AtomicBool,
) -> Result<(), String> {
    let c: Config = leer_json(&crate::scope_audit::ruta_segura(repo, CONFIG)?)?;
    if !(1..=60).contains(&c.minutos)
        || c.metricas.is_empty()
        || c.metricas
            .iter()
            .any(|(n, m)| n.trim().is_empty() || n.contains(['|', '\n', '\r']) || m.tolerancia < 0.)
    {
        return Err(format!(
            "{CONFIG} requiere minutos de 1 a 60, métricas con nombre y tolerancia no negativa"
        ));
    }
    let mut lectura = vec![repo.to_owned()];
    let salida = repo.join(format!(".resultado-{}.json", Uuid::new_v4()));
    let mut env = vec![
        (
            "QUIMERA_PRUEBA_RESULTADO".into(),
            salida.display().to_string(),
        ),
        ("TMPDIR".into(), repo.display().to_string()),
        ("XDG_CONFIG_HOME".into(), repo.display().to_string()),
        ("XDG_CACHE_HOME".into(), repo.display().to_string()),
        (
            "CARGO_TARGET_DIR".into(),
            repo.join("target").display().to_string(),
        ),
    ];
    if let Some(dir) = datos(&p.repo, r)? {
        env.push(("QUIMERA_PRUEBA_DATOS".into(), dir.display().to_string()));
        lectura.push(dir);
    }
    let partes: Vec<_> = c.comando.iter().map(String::as_str).collect();
    let (programa, args) = match partes.as_slice() {
        ["bun", archivo]
            if !archivo.starts_with('-')
                && archivo.rsplit_once('.').is_some_and(|(_, ext)| {
                    matches!(
                        ext,
                        "js" | "jsx" | "ts" | "tsx" | "mjs" | "mts" | "cjs" | "cts"
                    )
                })
                && crate::scope_audit::ruta_segura(repo, archivo)?.is_file() =>
        {
            if crate::dependencias_stack::instalacion_en_fase() {
                let origen = crate::scope_audit::ruta_sin_enlaces(&p.repo, ".quimera-deps/bun")?;
                if origen.is_dir() {
                    let destino = crate::scope_audit::ruta_sin_enlaces(repo, ".quimera-deps/bun")?;
                    crate::arranque_proyecto::copiar_cache_bun(&origen, &destino)?;
                }
            } else {
                crate::dependencias_stack::reutilizar_modulos(&p.repo, repo)?
            }
            crate::arranque_proyecto::preparar_prueba_bun(repo, archivo, cancelar)?;
            (
                "bun",
                vec![
                    "--bun".into(),
                    "--no-install".into(),
                    format!("./{archivo}"),
                ],
            )
        }
        ["cargo", accion @ ("run" | "test")] => {
            ("cargo", vec![accion.to_string(), "--offline".into()])
        }
        _ => {
            return Err(
                "comando debe ser bun <archivo del repositorio>, cargo run o cargo test".into(),
            );
        }
    };
    let sol = SolicitudAislada {
        programa: crate::arranque_proyecto::buscar_programa(programa)
            .ok_or_else(|| format!("Falta {programa} en el entorno de la prueba real"))?
            .to_string_lossy()
            .into_owned(),
        args,
        cwd: repo.into(),
        lectura_rx: lectura,
        escritura_rw: vec![repo.into()],
        denegadas: vec![],
        permitir_red: false,
        modo: ModoAislamiento::Pruebas,
        limpiar_descendientes: true,
        permitir_llavero_agy: false,
        env,
        timeout_ms: Some(c.minutos * 60000),
        silence_timeout_ms: None,
    };
    let fin = correr(&sol, cancelar)?;
    if cancelar.load(std::sync::atomic::Ordering::SeqCst) {
        return Err("CANCELLED".into());
    }
    if fin.exit_code != 0 {
        return Err(format!(
            "Prueba real terminó con código {}: {:.500}",
            fin.exit_code, fin.stderr
        ));
    }
    let ruta =
        crate::scope_audit::ruta_sin_enlaces(repo, salida.file_name().unwrap().to_str().unwrap())?;
    if !ruta.is_file() {
        return Err("Falta QUIMERA_PRUEBA_RESULTADO".into());
    }
    r.evaluar(&c, leer_json(&ruta)?)
}

pub(super) fn medir(
    correr: Lanzar,
    data: &Path,
    p: &ProyectoCierre,
    cancelar: &AtomicBool,
) -> Result<Option<Resultado>, String> {
    let configuracion = git_seguro(&p.repo, &["ls-tree", &p.commit, "--", CONFIG]);
    if configuracion.as_deref().is_ok_and(str::is_empty) {
        return Ok(None);
    }
    let mut r = Resultado {
        commit: p.commit.clone(),
        fecha: crate::objetivos::tiempo_actual_rfc3339(),
        ..Default::default()
    };
    let base = data.join("pruebas-reales").join(format!(
        "{}.json",
        hex::encode(Sha256::digest(p.repo.as_os_str().as_encoded_bytes()))
    ));
    let resultado = (|| {
        configuracion?;
        if cancelar.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("CANCELLED".to_string());
        }
        if base.try_exists().map_err(|e| e.to_string())? {
            r.antes = leer_json::<Resultado>(&base)?.ahora;
        }
        copia(p, |repo| ejecutar(correr, repo, p, &mut r, cancelar))?;
        if cancelar.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("CANCELLED".to_string());
        }
        JsonObjetivosStore::escribir_atomico(
            &base,
            &serde_json::to_vec(&r).map_err(|e| e.to_string())?,
        )
    })();
    if let Err(e) = resultado {
        if e.contains("CANCELLED") {
            r.regresion = false;
        }
        r.error = Some(crate::secretos::redactar(&e))
    }
    Ok(Some(r))
}

pub(super) fn intentos(o: &Objetivo) -> usize {
    o.tareas
        .iter()
        .filter(|t| {
            // El despacho sustituye motivo. El plan de la fase conserva la causa original.
            reparacion::es_reparacion(&t.entrada.id)
                && t.entrada.variantes.iter().any(|variante| {
                    variante
                        .manifiesto
                        .pointer("/datos_proyecto/plan_fase/detalle")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|detalle| detalle.starts_with(PREFIJO))
                })
        })
        .count()
}

#[test]
fn comparacion_real() {
    use serde_json::json;
    let c: Config = serde_json::from_value(json!({
        "comando":["cargo","test"], "minutos":1,
        "metricas":{"cantidad":{"mejor":"mayor","tolerancia":0.5},"rotos":{"mejor":"menor","limite":0}}
    })).unwrap();
    let mut r = Resultado::default();
    for (n, rotos, ok) in [
        (200, 0, true),
        (400, 0, true),
        (398, 0, true),
        (395, 0, false),
        (500, 1, false),
    ] {
        r.regresion = false;
        let informe =
            serde_json::from_value(json!({"metricas":{"cantidad":n,"rotos":rotos}})).unwrap();
        assert_eq!(r.evaluar(&c, informe).is_ok(), ok);
        if ok {
            r.antes = r.ahora.clone()
        } else {
            assert!(r.regresion)
        }
    }
    assert_eq!(r.antes["cantidad"], 398.);
    r.regresion = false;
    assert!(
        r.evaluar(
            &c,
            Informe {
                metricas: Valores::new(),
                detalle: None
            }
        )
        .is_err()
    );
    assert!(!r.regresion);
    assert!(serde_json::from_str::<Informe>(r#"{"metricas":{"a":1e999}}"#).is_err());
}
