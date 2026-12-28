use crate::{
    Paso,
    deteccion::{Archivos, Ecosistema},
};

type Entorno = &'static [(&'static str, &'static str)];

/// Adapta un comando del catálogo después de borrar el lock del paso.
pub fn comando_para_regenerar_lock(ecosistema: &str, comando: &str) -> String {
    // Los sufijos dejan intacto el prefijo de la carpeta.
    let (estricto, regenerar) = match ecosistema {
        // Las fases de Fiber usan la caché normal de Cargo en otros worktrees.
        "Cargo" => (r#"CARGO_HOME="$PWD/.quimera-deps/cargo" cargo fetch --locked"#, "cargo fetch"),
        "Yarn" => ("yarn install --immutable --mode=skip-build", "yarn install --no-immutable --mode=skip-build"),
        "uv" => ("uv sync --frozen", "uv sync"),
        ".NET" => ("dotnet restore --locked-mode", "dotnet restore --use-lock-file"),
        "Dart" => ("dart pub get --enforce-lockfile", "dart pub get"),
        "Flutter" => ("flutter pub get --enforce-lockfile --no-example; }", "flutter pub get --no-example; }"),
        "Bundler" => ("BUNDLE_DEPLOYMENT=true bundle install", "bundle install"),
        "Go" => ("go mod download", "go mod download all"),
        "Gradle" => (" quimeraResolverDependencias", " quimeraResolverDependencias --write-locks"),
        _ => return comando.to_owned(),
    };
    match comando.strip_suffix(estricto) {
        Some(prefijo) => format!("{prefijo}{regenerar}"),
        None => comando.to_owned(),
    }
}

pub(crate) fn paso(
    dir: &str,
    eco: Ecosistema,
    archivos: &Archivos<'_>,
    es_flutter: &impl Fn(&str) -> bool,
    app_nueva: bool,
) -> Result<Paso, String> {
    use Ecosistema::*;
    let tiene = |nombre| archivos.contains(nombre);
    let (nombre, herramientas, instalar, pruebas, entorno, ignorar, ejecuta_codigo): (
        &str,
        &[(&str, &str)],
        &str,
        &str,
        Entorno,
        &[&str],
        bool,
    ) = match eco {
        Bun => (
            "Bun",
            &[("bun", "Bun")],
            if app_nueva { "bun install --ignore-scripts" } else { "bun install --frozen-lockfile --ignore-scripts" },
            "bun test",
            &[("BUN_INSTALL_CACHE_DIR", ".quimera-deps/bun")],
            &["node_modules/"],
            tiene("bunfig.toml"),
        ),
        Npm => (
            "npm",
            &[("npm", "npm"), ("node", "Node.js")],
            if app_nueva { "npm install --ignore-scripts --no-audit --no-fund" } else { "npm ci --ignore-scripts --no-audit --no-fund" },
            "npm test",
            &[("npm_config_cache", ".quimera-deps/npm")],
            &["node_modules/"],
            tiene(".npmrc"),
        ),
        Pnpm => (
            "pnpm",
            &[("pnpm", "pnpm"), ("node", "Node.js")],
            if app_nueva { "pnpm install --no-frozen-lockfile --fix-lockfile --ignore-scripts --ignore-pnpmfile --store-dir .quimera-deps/pnpm/store" } else { "pnpm install --frozen-lockfile --ignore-scripts --ignore-pnpmfile --store-dir .quimera-deps/pnpm/store" },
            "pnpm test",
            &[
                ("PNPM_HOME", ".quimera-deps/pnpm"),
                ("XDG_CACHE_HOME", ".quimera-deps/pnpm/cache"),
                ("npm_config_store_dir", ".quimera-deps/pnpm/store"),
                ("npm_config_cache", ".quimera-deps/pnpm/cache"),
                ("COREPACK_HOME", ".quimera-deps/pnpm/corepack"),
                ("COREPACK_ENABLE_AUTO_PIN", "!0"),
            ],
            &["node_modules/"],
            tiene(".npmrc"),
        ),
        Yarn if tiene(".yarnrc.yml") => (
            "Yarn",
            &[("yarn", "Yarn"), ("node", "Node.js")],
            "yarn install --immutable --mode=skip-build",
            "yarn test",
            &[
                ("YARN_ENABLE_GLOBAL_CACHE", "!false"),
                ("YARN_ENABLE_SCRIPTS", "!false"),
                ("YARN_CACHE_FOLDER", ".quimera-deps/yarn/cache"),
                ("YARN_GLOBAL_FOLDER", ".quimera-deps/yarn/global"),
                ("COREPACK_HOME", ".quimera-deps/yarn/corepack"),
                ("COREPACK_ENABLE_AUTO_PIN", "!0"),
            ],
            &[
                "node_modules/",
                ".pnp.cjs",
                ".pnp.loader.mjs",
                ".pnp.data.json",
                ".yarn/install-state.gz",
                ".yarn/unplugged/",
            ],
            true,
        ),
        Yarn => (
            "Yarn",
            &[("yarn", "Yarn"), ("node", "Node.js")],
            if app_nueva { "yarn install --ignore-scripts --non-interactive" } else { "yarn install --frozen-lockfile --ignore-scripts --non-interactive" },
            "yarn test",
            &[
                ("YARN_CACHE_FOLDER", ".quimera-deps/yarn/cache"),
                ("COREPACK_HOME", ".quimera-deps/yarn/corepack"),
                ("COREPACK_ENABLE_AUTO_PIN", "!0"),
            ],
            &["node_modules/"],
            tiene(".yarnrc") || tiene(".npmrc"),
        ),
        Uv => (
            "uv",
            &[("uv", "uv")],
            "uv sync --frozen",
            "uv run --offline --no-sync python -m pytest -q",
            &[
                ("UV_CACHE_DIR", ".quimera-deps/uv/cache"),
                ("UV_PYTHON_INSTALL_DIR", ".quimera-deps/uv/python"),
            ],
            &[".venv/", "__pycache__/", ".pytest_cache/"],
            true,
        ),
        Poetry => (
            "Poetry",
            &[("poetry", "Poetry"), ("python3", "Python 3")],
            "poetry --no-plugins install --no-root --no-interaction",
            "poetry --no-plugins run python -m pytest -q",
            &[
                ("POETRY_VIRTUALENVS_IN_PROJECT", "!true"),
                ("POETRY_CACHE_DIR", ".quimera-deps/poetry"),
            ],
            &[".venv/", "__pycache__/", ".pytest_cache/"],
            true,
        ),
        Pip => (
            "pip",
            &[("python3", "Python 3")],
            "python3 -m pip install --disable-pip-version-check -r requirements.txt --target .quimera-deps/python",
            "python3 -m pytest -q",
            &[
                ("PIP_CACHE_DIR", ".quimera-deps/pip"),
                ("PYTHONPATH", ".quimera-deps/python"),
            ],
            &["__pycache__/", ".pytest_cache/"],
            true,
        ),
        Cargo => (
            "Cargo",
            &[("cargo", "Cargo")],
            if tiene("Cargo.lock") {
                "cargo fetch --locked"
            } else {
                "cargo fetch"
            },
            "cargo test --offline",
            &[("CARGO_HOME", ".quimera-deps/cargo")],
            &["target/"],
            tiene(".cargo/config.toml"),
        ),
        Go => (
            "Go",
            &[("go", "Go")],
            "go mod download",
            "go test ./...",
            &[
                ("GOMODCACHE", ".quimera-deps/go/mod"),
                ("GOCACHE", ".quimera-deps/go/build"),
                ("GOPATH", ".quimera-deps/go"),
                ("GOFLAGS", "!-mod=mod"),
                ("GOTOOLCHAIN", "!local"),
            ],
            &[],
            false,
        ),
        Gradle => {
            // El informe `dependencies` resuelve metadatos. El init script también descarga los artefactos.
            const RESOLVER: &str = r#"mkdir -p .quimera-deps/gradle && printf '%s' 'gradle.projectsEvaluated { allprojects { p -> p.tasks.register("quimeraResolverDependencias") { doLast { p.configurations.findAll { it.canBeResolved }.each { it.resolve() } } } } }' > .quimera-deps/gradle/resolver.gradle"#;
            let (herramientas, instalar, pruebas): (&[(&str, &str)], _, _) = if tiene("gradlew") {
                (
                    &[("java", "Java (JDK)")],
                    "sh ./gradlew --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias",
                    "sh ./gradlew --no-daemon --offline test",
                )
            } else {
                (
                    &[("gradle", "Gradle"), ("java", "Java (JDK)")],
                    "gradle --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias",
                    "gradle --no-daemon --offline test",
                )
            };
            let mut paso = armar(
                dir,
                "Gradle",
                herramientas,
                instalar,
                pruebas,
                &[("GRADLE_USER_HOME", ".quimera-deps/gradle")],
                &[".gradle/", ".kotlin/", "build/"],
                true,
            )?;
            paso.instalar = prefijo_carpeta(dir)?
                + RESOLVER
                + " && "
                + paso.instalar.strip_prefix(&prefijo_carpeta(dir)?).unwrap();
            return Ok(paso);
        }
        Maven => (
            "Maven",
            &[("mvn", "Maven"), ("java", "Java (JDK)")],
            "mvn -B -Dmaven.repo.local=.quimera-deps/maven/repo dependency:go-offline",
            "mvn -B -o -Dmaven.repo.local=.quimera-deps/maven/repo test",
            &[("MAVEN_USER_HOME", ".quimera-deps/maven")],
            &["target/"],
            true,
        ),
        Dotnet => (
            ".NET",
            &[("dotnet", ".NET SDK")],
            if tiene("packages.lock.json") {
                "dotnet restore --locked-mode"
            } else {
                "dotnet restore"
            },
            "dotnet test --no-restore",
            &[
                ("DOTNET_CLI_HOME", ".quimera-deps/dotnet/home"),
                ("DOTNET_CLI_TELEMETRY_OPTOUT", "!1"),
                ("NUGET_PACKAGES", ".quimera-deps/dotnet/packages"),
                ("NUGET_HTTP_CACHE_PATH", ".quimera-deps/dotnet/http"),
                ("NUGET_PLUGINS_CACHE_PATH", ".quimera-deps/dotnet/plugins"),
            ],
            &["obj/", "bin/"],
            true,
        ),
        Pub if es_flutter(dir) => (
            "Flutter",
            &[("flutter", "Flutter"), ("realpath", "realpath")],
            if tiene("pubspec.lock") {
                "./.quimera-deps/flutter/sdk/bin/flutter pub get --enforce-lockfile --no-example"
            } else {
                "./.quimera-deps/flutter/sdk/bin/flutter pub get --no-example"
            },
            "./.quimera-deps/flutter/sdk/bin/flutter test --no-pub",
            &[
                ("PUB_CACHE", ".quimera-deps/pub"),
                ("FLUTTER_SUPPRESS_ANALYTICS", "!true"),
            ],
            &[
                ".dart_tool/",
                ".flutter-plugins",
                ".flutter-plugins-dependencies",
                "build/",
            ],
            true,
        ),
        Pub => (
            "Dart",
            &[("dart", "Dart")],
            if tiene("pubspec.lock") {
                "dart pub get --enforce-lockfile"
            } else {
                "dart pub get"
            },
            "dart test",
            &[("PUB_CACHE", ".quimera-deps/pub")],
            &[".dart_tool/", "build/"],
            true,
        ),
        Composer => (
            "Composer",
            &[("composer", "Composer"), ("php", "PHP")],
            "composer install --no-plugins --no-scripts --no-interaction",
            "php vendor/bin/phpunit",
            &[
                ("COMPOSER_HOME", ".quimera-deps/composer/home"),
                ("COMPOSER_CACHE_DIR", ".quimera-deps/composer/cache"),
            ],
            &["vendor/", ".phpunit.cache/", ".phpunit.result.cache"],
            false,
        ),
        Bundler => (
            "Bundler",
            &[("bundle", "Bundler"), ("ruby", "Ruby")],
            if tiene("Gemfile.lock") {
                "BUNDLE_DEPLOYMENT=true bundle install"
            } else {
                "bundle install"
            },
            "bundle exec rake test",
            &[
                ("BUNDLE_PATH", ".quimera-deps/bundler/gems"),
                ("BUNDLE_USER_HOME", ".quimera-deps/bundler"),
                ("BUNDLE_APP_CONFIG", ".quimera-deps/bundler/config"),
            ],
            &[".bundle/", "vendor/"],
            true,
        ),
    };
    let mut paso = armar(
        dir,
        nombre,
        herramientas,
        instalar,
        pruebas,
        entorno,
        ignorar,
        ejecuta_codigo,
    )?;
    let lock_generado = match eco {
        Cargo if !tiene("Cargo.lock") => Some("Cargo.lock"),
        Go if !tiene("go.sum") => Some("go.sum"),
        Pub if !tiene("pubspec.lock") => Some("pubspec.lock"),
        Composer if !tiene("composer.lock") => Some("composer.lock"),
        Bundler if !tiene("Gemfile.lock") => Some("Gemfile.lock"),
        _ => None,
    };
    if let Some(lock) = lock_generado.filter(|_| !app_nueva) {
        let cd = prefijo_carpeta(dir)?;
        let comando = paso.instalar.strip_prefix(&cd).unwrap();
        paso.instalar = format!(
            r#"{cd}if [ -e {lock} ] || [ -L {lock} ]; then {comando}; else estado=0; {comando} || estado=$?; rm -f {lock} && exit "$estado"; fi"#
        );
    }
    if nombre == "Flutter" {
        // Flutter abre el lock de su SDK incluso con PUB_CACHE definido.
        // Copiar el SDK mantiene ese lock y todas las escrituras dentro del proyecto.
        const SDK: &str = r#"dest=.quimera-deps/flutter/sdk; if [ ! -x "$dest/bin/flutter" ]; then bin=$(command -v flutter) && origen=$(realpath "$bin") && origen=${origen%/bin/flutter} && test -f "$origen/bin/internal/shared.sh" && mkdir -p .quimera-deps/flutter && tmp=$(mktemp -d .quimera-deps/flutter/copia.XXXXXXXX) && (cp -pR "$origen" "$tmp/sdk" && mv "$tmp/sdk" "$dest"; estado=$?; rm -rf "$tmp"; exit "$estado") || { printf '%s\n' 'No se pudo copiar el SDK de Flutter a la carpeta del proyecto.' >&2; exit 1; }; fi"#;
        let cd = prefijo_carpeta(dir)?;
        paso.instalar = format!(
            "{cd}{{ {SDK}; {}; }}",
            paso.instalar.strip_prefix(&cd).unwrap()
        );
    }
    Ok(paso)
}

fn prefijo_carpeta(dir: &str) -> Result<String, String> {
    if dir.is_empty() {
        return Ok(String::new());
    }
    if dir.chars().any(crate::invisible) {
        return Err(format!(
            "La ruta «{dir}» contiene caracteres incompatibles con el plan de preparación."
        ));
    }
    Ok(format!("cd './{}' && ", dir.replace('\'', "'\\''")))
}

fn expresion_entorno(entorno: Entorno) -> String {
    entorno
        .iter()
        .map(|(k, v)| match v.strip_prefix('!') {
            Some(literal) => format!("{k}={literal} "),
            None => format!("{k}=\"$PWD/{v}\" "),
        })
        .collect()
}

fn armar(
    dir: &str,
    ecosistema: &'static str,
    herramientas: &[(&'static str, &'static str)],
    instalar: &str,
    pruebas: &str,
    entorno: Entorno,
    ignorar: &'static [&'static str],
    ejecuta_codigo_al_instalar: bool,
) -> Result<Paso, String> {
    let cd = prefijo_carpeta(dir)?;
    let asignaciones = expresion_entorno(entorno);
    Ok(Paso {
        ecosistema,
        carpeta: dir.into(),
        instalar: format!("{cd}{asignaciones}{instalar}"),
        pruebas: format!("{cd}{asignaciones}{pruebas}"),
        ejecuta_codigo_al_instalar,
        entorno_pruebas: entorno.to_vec(),
        argv_pruebas: pruebas.split_whitespace().map(str::to_owned).collect(),
        herramientas: herramientas.to_vec(),
        ignorar,
    })
}
