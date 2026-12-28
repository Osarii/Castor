use super::*;

#[test]
fn archivos_de_instalacion_son_del_gestor_y_la_carpeta_del_plan() {
    for (manifiesto, esperados) in [
        ("package.json", vec!["package.json", "bun.lock", "bun.lockb"]),
        ("package-lock.json", vec!["package.json", "package-lock.json", "npm-shrinkwrap.json"]),
        ("pnpm-lock.yaml", vec!["package.json", "pnpm-lock.yaml", "pnpm-workspace.yaml"]),
        ("yarn.lock", vec!["package.json", "yarn.lock"]),
        ("Cargo.toml", vec!["Cargo.toml", "Cargo.lock"]),
        ("pubspec.yaml", vec!["pubspec.yaml", "pubspec.lock"]),
        ("go.mod", vec!["go.mod", "go.sum"]),
        ("requirements.txt", vec!["requirements.txt"]),
        ("pom.xml", vec!["pom.xml"]),
    ] {
        let ruta = format!("app/{manifiesto}");
        let plan = planificar_app([ruta.as_str()], |_| false, None).unwrap();
        assert_eq!(plan.archivos_instalacion(), esperados.iter().map(|n| format!("app/{n}")).collect::<Vec<_>>());
        assert!(!plan.archivos_instalacion().iter().any(|n| n.ends_with("castor.json")));
    }
}

#[test]
fn app_nueva_detecta_el_manifiesto_y_permite_generar_locks_sin_cambiar_el_modo_anterior() {
    assert!(planificar(["package.json"], |_| false, None).unwrap().pasos.is_empty());
    for archivos in [vec!["package.json"], vec!["package.json", "bun.lock"]] {
        let plan = planificar_app(archivos, |_| false, None).unwrap();
        assert_eq!(plan.pasos.len(), 1);
        assert!(plan.pasos[0].instalar.ends_with("bun install --ignore-scripts"));
        assert!(!plan.pasos[0].ejecuta_codigo_al_instalar);
    }
    assert!(planificar_app(["package.json", "bunfig.toml"], |_| false, None).unwrap().pasos[0].ejecuta_codigo_al_instalar);
}

#[test]
fn comandos_de_app_regeneran_el_lock_en_la_carpeta_del_paso() {
    for (ecosistema, archivos, cambio) in [
        ("Cargo", &["Cargo.toml", "Cargo.lock"][..], Some((
            r#"CARGO_HOME="$PWD/.quimera-deps/cargo" cargo fetch --locked"#, "cargo fetch",
        ))),
        ("Yarn", &["yarn.lock", ".yarnrc.yml"], Some((
            "yarn install --immutable --mode=skip-build",
            "yarn install --no-immutable --mode=skip-build",
        ))),
        ("uv", &["uv.lock"], Some(("uv sync --frozen", "uv sync"))),
        (".NET", &["App.csproj", "packages.lock.json"], Some((
            "dotnet restore --locked-mode", "dotnet restore --use-lock-file",
        ))),
        ("Dart", &["pubspec.lock"], Some(("dart pub get --enforce-lockfile", "dart pub get"))),
        ("Flutter", &["pubspec.lock"], Some((
            "flutter pub get --enforce-lockfile --no-example; }", "flutter pub get --no-example; }",
        ))),
        ("Bundler", &["Gemfile.lock"], Some(("BUNDLE_DEPLOYMENT=true bundle install", "bundle install"))),
        ("Go", &["go.mod", "go.sum"], Some(("go mod download", "go mod download all"))),
        ("Gradle", &["build.gradle", "gradle.lockfile"], Some((
            "gradle --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias",
            "gradle --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias --write-locks",
        ))),
        ("Gradle", &["gradlew", "gradle.lockfile"], Some((
            "sh ./gradlew --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias",
            "sh ./gradlew --no-daemon -I .quimera-deps/gradle/resolver.gradle quimeraResolverDependencias --write-locks",
        ))),
        ("Bun", &["bun.lock"], None),
        ("npm", &["package-lock.json"], None),
        ("pnpm", &["pnpm-lock.yaml"], None),
        ("Yarn", &["yarn.lock"], None),
        ("Poetry", &["poetry.lock"], None),
        ("Composer", &["composer.lock"], None),
        ("pip", &["requirements.txt"], None),
        ("Maven", &["pom.xml"], None),
    ] {
        for carpeta in ["", "app con espacios", "x --locked"] {
            let rutas: Vec<_> = archivos.iter().map(|archivo| {
                if carpeta.is_empty() { (*archivo).to_owned() } else { format!("{carpeta}/{archivo}") }
            }).collect();
            let plan = planificar_app(rutas.iter().map(String::as_str), |_| ecosistema == "Flutter", None).unwrap();
            assert_eq!(plan.pasos.len(), 1);
            let paso = &plan.pasos[0];
            assert_eq!(paso.ecosistema, ecosistema);
            let esperado = match cambio {
                Some((antes, despues)) => format!("{}{despues}", paso.instalar.strip_suffix(antes).unwrap()),
                None => paso.instalar.clone(),
            };
            assert_eq!(
                comando_para_regenerar_lock(paso.ecosistema, &paso.instalar),
                esperado,
                "{ecosistema} en {carpeta:?}",
            );
        }
    }
}

#[test]
fn detecta_cada_ecosistema_por_sus_archivos() {
    for (archivo, nombre) in [
        ("bun.lock", "Bun"),
        ("bun.lockb", "Bun"),
        ("package-lock.json", "npm"),
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "Yarn"),
        ("uv.lock", "uv"),
        ("poetry.lock", "Poetry"),
        ("requirements.txt", "pip"),
        ("Cargo.lock", "Cargo"),
        ("Cargo.toml", "Cargo"),
        ("go.mod", "Go"),
        ("go.sum", "Go"),
        ("build.gradle", "Gradle"),
        ("build.gradle.kts", "Gradle"),
        ("gradlew", "Gradle"),
        ("pom.xml", "Maven"),
        ("App.csproj", ".NET"),
        ("packages.lock.json", ".NET"),
        ("pubspec.yaml", "Dart"),
        ("pubspec.lock", "Dart"),
        ("composer.json", "Composer"),
        ("composer.lock", "Composer"),
        ("Gemfile", "Bundler"),
        ("Gemfile.lock", "Bundler"),
    ] {
        let plan = planificar([archivo], |_| false, None).unwrap();
        assert_eq!(plan.pasos.len(), 1, "{archivo}");
        assert_eq!(plan.pasos[0].ecosistema, nombre, "{archivo}");
    }
    let plan = planificar(["pubspec.yaml"], |_| true, None).unwrap();
    assert_eq!(plan.pasos[0].ecosistema, "Flutter");
}

#[test]
fn combina_paquetes_y_sus_caches_dentro_de_cada_carpeta() {
    let plan = planificar(
        [
            "bun.lock",
            "src-tauri/Cargo.lock",
            "src-tauri/Cargo.toml",
            "backend/go.mod",
            "node_modules/ajeno/package-lock.json",
            "vendor/ajeno/Gemfile",
        ],
        |_| false,
        None,
    )
    .unwrap();
    assert_eq!(plan.pasos.len(), 3);
    let [bun, go, cargo] = plan.pasos.as_slice() else {
        unreachable!()
    };
    assert!(
        bun.instalar
            .contains("bun install --frozen-lockfile --ignore-scripts")
    );
    assert!(
        bun.pruebas
            .contains("BUN_INSTALL_CACHE_DIR=\"$PWD/.quimera-deps/bun\"")
    );
    assert!(
        go.instalar
            .contains("GOMODCACHE=\"$PWD/.quimera-deps/go/mod\"")
    );
    assert!(go.pruebas.contains("GOTOOLCHAIN=local go test ./..."));
    assert!(
        cargo
            .instalar
            .starts_with("cd './src-tauri' && CARGO_HOME=")
    );
    assert!(cargo.instalar.ends_with("cargo fetch --locked"));
    assert!(cargo.pruebas.ends_with("cargo test --offline"));
    let ignore = plan.gitignore("original\n!.quimera-deps/\n");
    assert!(ignore.ends_with(".quimera-deps/\nnode_modules/\ntarget/\n"));
    assert_eq!(plan.gitignore(&ignore), ignore);
}

#[test]
fn respeta_bloqueos_controles_y_advertencias_del_catalogo() {
    for (archivos, comando, ejecuta) in [
        (&["package-lock.json"][..], "npm ci --ignore-scripts", false),
        (
            &["pnpm-lock.yaml"][..],
            "pnpm install --frozen-lockfile --ignore-scripts",
            false,
        ),
        (
            &["yarn.lock"][..],
            "yarn install --frozen-lockfile --ignore-scripts",
            false,
        ),
        (
            &["yarn.lock", ".yarnrc.yml"][..],
            "yarn install --immutable --mode=skip-build",
            true,
        ),
        (&["uv.lock"][..], "uv sync --frozen", true),
        (&["poetry.lock"][..], "install --no-root", true),
        (
            &["requirements.txt"][..],
            "--target .quimera-deps/python",
            true,
        ),
        (&["gradlew"][..], "sh ./gradlew --no-daemon", true),
        (&["pom.xml"][..], "dependency:go-offline", true),
        (
            &["App.csproj", "packages.lock.json"][..],
            "dotnet restore --locked-mode",
            true,
        ),
        (&["App.csproj"][..], "dotnet restore", true),
        (
            &["pubspec.lock"][..],
            "flutter pub get --enforce-lockfile",
            true,
        ),
        (
            &["composer.lock"][..],
            "composer install --no-plugins --no-scripts",
            false,
        ),
        (
            &["Gemfile.lock"][..],
            "BUNDLE_DEPLOYMENT=true bundle install",
            true,
        ),
    ] {
        let plan = planificar(archivos.iter().copied(), |_| true, None).unwrap();
        let paso = &plan.pasos[0];
        assert!(paso.instalar.contains(comando), "{}", paso.instalar);
        assert!(
            paso.entorno_pruebas
                .iter()
                .any(|(_, dir)| dir.starts_with(".quimera-deps/"))
        );
        assert_eq!(paso.ejecuta_codigo_al_instalar, ejecuta, "{comando}");
    }
}

#[test]
fn json_respeta_formato_y_limites_de_fiber() {
    let plan = planificar(["app con 'espacios'/requirements.txt"], |_| false, None).unwrap();
    let bytes = plan.castor_json().unwrap();
    let valor: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(bytes.len() <= 16 * 1024);
    assert_eq!(valor["preparacion"][0], plan.pasos[0].instalar);
    assert_eq!(valor["limpieza"], serde_json::json!([]));
    assert_eq!(valor["red"], true);
    assert!((1..=1800).contains(&valor["timeout_segundos"].as_u64().unwrap()));
    assert!(
        plan.pasos[0]
            .instalar
            .starts_with("cd './app con '\\''espacios'")
    );
    assert!(planificar(["mal\nicioso/go.mod"], |_| false, None).is_err());
    let rutas: Vec<_> = (0..21).map(|i| format!("app{i}/Cargo.lock")).collect();
    assert!(planificar(rutas.iter().map(String::as_str), |_| false, None).is_err());
    let rutas: Vec<_> = (0..19)
        .map(|i| format!("app{i}{}/requirements.txt", "a".repeat(1300)))
        .collect();
    assert!(
        planificar(rutas.iter().map(String::as_str), |_| false, None)
            .unwrap_err()
            .contains("16 KiB")
    );
}

#[test]
fn informa_herramienta_faltante_sin_ejecutarla() {
    let plan = planificar(
        ["requirements.txt", "otro/requirements.txt"],
        |_| false,
        Some(OsStr::new("")),
    )
    .unwrap();
    assert_eq!(
        plan.faltantes,
        ["Falta Python 3 para instalar las dependencias de esta app."]
    );
    let ruta = std::env::temp_dir().join(format!("quimera-deps-path-{}", std::process::id()));
    std::fs::create_dir(&ruta).unwrap();
    let bin = ruta.join("python3");
    std::fs::write(&bin, "esto no es un ejecutable válido").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let plan = planificar(["requirements.txt"], |_| false, Some(ruta.as_os_str())).unwrap();
    assert!(plan.faltantes.is_empty());
    std::fs::remove_dir_all(ruta).unwrap();
}

#[cfg(unix)]
#[test]
fn el_shell_acepta_los_comandos_del_catalogo_sin_ejecutarlos() {
    let plan = planificar(
        [
            "bun.lock",
            "npm/package-lock.json",
            "yarn/yarn.lock",
            "pnpm/pnpm-lock.yaml",
            "android/gradlew",
            "java/pom.xml",
            "dotnet/Test.csproj",
            "flutter/pubspec.yaml",
            "ruby/Gemfile",
            "php/composer.json",
            "python/requirements.txt",
            "poetry/poetry.lock",
            "uv/uv.lock",
            "go/go.mod",
            "cargo con 'espacios'/Cargo.toml",
        ],
        |dir| dir == "flutter",
        None,
    )
    .unwrap();
    for paso in plan.pasos {
        for comando in [paso.instalar, paso.pruebas] {
            let salida = std::process::Command::new("/bin/sh")
                .args(["-n", "-c", &comando])
                .output()
                .unwrap();
            assert!(
                salida.status.success(),
                "{comando}: {}",
                String::from_utf8_lossy(&salida.stderr)
            );
        }
    }
}
