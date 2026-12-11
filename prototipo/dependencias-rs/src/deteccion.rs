use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ecosistema {
    Bun,
    Npm,
    Pnpm,
    Yarn,
    Uv,
    Poetry,
    Pip,
    Cargo,
    Go,
    Gradle,
    Maven,
    Dotnet,
    Pub,
    Composer,
    Bundler,
}

pub(crate) type Archivos<'a> = BTreeSet<&'a str>;

/// Recibe rutas relativas de archivos regulares. Git y la selección del commit
/// quedan a cargo de quien llama.
pub(crate) fn detectar<'a>(
    rutas: impl IntoIterator<Item = &'a str>,
    app_nueva: bool,
) -> Vec<(&'a str, Ecosistema, Archivos<'a>)> {
    use Ecosistema::*;
    let mut carpetas = BTreeMap::<_, Archivos>::new();
    for ruta in rutas {
        let (dir, archivo) = ruta.rsplit_once('/').unwrap_or(("", ruta));
        if ruta.split('/').any(|p| {
            matches!(
                p,
                "" | "."
                    | ".."
                    | ".git"
                    | ".quimera-deps"
                    | "node_modules"
                    | ".venv"
                    | "vendor"
                    | "target"
            )
        }) {
            continue;
        }
        carpetas.entry(dir).or_default().insert(archivo);
    }
    let mut resultados = Vec::new();
    for (&dir, archivos) in &carpetas {
        let contiene = |nombres: &[&str]| nombres.iter().any(|n| archivos.contains(n));
        let cargo_ancestro = dir
            .match_indices('/')
            .map(|(i, _)| &dir[..i])
            .chain((!dir.is_empty()).then_some(""))
            .any(|d| carpetas.get(d).is_some_and(|a| a.contains("Cargo.toml")));
        for (ecosistema, presente) in [
            (Bun, contiene(&["bun.lock", "bun.lockb"]) || (app_nueva
                && contiene(&["package.json"])
                && !contiene(&["package-lock.json", "pnpm-lock.yaml", "yarn.lock"]))),
            (Npm, contiene(&["package-lock.json"])),
            (Pnpm, contiene(&["pnpm-lock.yaml"])),
            (Yarn, contiene(&["yarn.lock"])),
            (Uv, contiene(&["uv.lock"])),
            (Poetry, contiene(&["poetry.lock"])),
            (Pip, contiene(&["requirements.txt"])),
            (
                Cargo,
                contiene(&["Cargo.lock"]) || (!cargo_ancestro && contiene(&["Cargo.toml"])),
            ),
            (Go, contiene(&["go.mod", "go.sum"])),
            (
                Gradle,
                contiene(&["build.gradle", "build.gradle.kts", "gradlew"]),
            ),
            (Maven, contiene(&["pom.xml"])),
            (
                Dotnet,
                contiene(&["packages.lock.json"])
                    || archivos.iter().any(|p| p.ends_with(".csproj")),
            ),
            (Pub, contiene(&["pubspec.yaml", "pubspec.lock"])),
            (Composer, contiene(&["composer.json", "composer.lock"])),
            (Bundler, contiene(&["Gemfile", "Gemfile.lock"])),
        ] {
            if presente {
                let mut configuracion = archivos.clone();
                for padre in dir
                    .match_indices('/')
                    .map(|(i, _)| &dir[..i])
                    .chain((!dir.is_empty()).then_some(""))
                {
                    for marcador in [".npmrc", ".yarnrc", ".yarnrc.yml", "bunfig.toml"] {
                        if carpetas.get(padre).is_some_and(|a| a.contains(marcador)) {
                            configuracion.insert(marcador);
                        }
                    }
                }
                if ecosistema == Cargo {
                    for padre in dir
                        .match_indices('/')
                        .map(|(i, _)| &dir[..i])
                        .chain((!dir.is_empty()).then_some(""))
                        .chain(Some(dir))
                    {
                        let cargo = if padre.is_empty() {
                            ".cargo".into()
                        } else {
                            format!("{padre}/.cargo")
                        };
                        if carpetas
                            .get(cargo.as_str())
                            .is_some_and(|a| a.contains("config.toml") || a.contains("config"))
                        {
                            configuracion.insert(".cargo/config.toml");
                        }
                    }
                }
                resultados.push((dir, ecosistema, configuracion));
            }
        }
    }
    resultados
}
