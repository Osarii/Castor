use super::*;

#[test]
fn construye_los_argumentos_sin_interpretar_el_prompt() {
    let comando = comando(
        Path::new("/bin/codex"),
        Path::new("/tmp/cuenta de prueba"),
        Path::new("/tmp/carpeta con espacios"),
        Path::new("/tmp/resumen.md"),
        "--sandbox danger-full-access; texto del usuario",
    );
    assert_eq!(comando.get_program(), "/bin/codex");
    assert_eq!(
        comando.get_args().collect::<Vec<_>>(),
        [
            "exec",
            "--json",
            "--ignore-user-config",
            "-c",
            "skills.include_instructions=false",
            "--sandbox",
            "read-only",
            "--cd",
            "/tmp/carpeta con espacios",
            "--ephemeral",
            "--skip-git-repo-check",
            "--output-last-message",
            "/tmp/resumen.md",
            "--ignore-rules",
            "--disable",
            "apps",
            "--disable",
            "hooks",
            "--",
            "--sandbox danger-full-access; texto del usuario",
        ]
    );
    let (variable, valor) = comando.get_envs().next().unwrap();
    assert_eq!(variable, "CODEX_HOME");
    assert_eq!(valor.unwrap(), "/tmp/cuenta de prueba");
}

#[cfg(unix)]
#[test]
fn lee_el_archivo_del_cli_falso_y_descarta_el_diagnostico_crudo() {
    let temporal = Temporal::nuevo().unwrap();
    let salida = temporal.0.join("archivo con espacios.md");
    let cancelar = AtomicBool::new(false);
    let mut cli = Command::new("/bin/sh");
    cli.args([
        "-c",
        "printf '# Facturas\n' > \"$1\"; printf 'progreso privado\n'",
        "cli",
    ])
    .arg(&salida);
    let resumen = ejecutar_cli(&mut cli, &salida, None, &cancelar, Duration::from_secs(3)).unwrap();
    assert_eq!(resumen, "# Facturas\n");
    let mut cli = Command::new("/bin/sh");
    cli.args(["-c", "cat > \"$1\"", "cli"]).arg(&salida);
    let resumen = ejecutar_cli(
        &mut cli,
        &salida,
        Some("# Contexto largo"),
        &cancelar,
        Duration::from_secs(3),
    )
    .unwrap();
    assert_eq!(resumen, "# Contexto largo");
    for (mensaje, causa) in [
        ("usage limit", "cuota"),
        ("session expired", "sesión"),
        ("desconocido", "no pudo completar"),
    ] {
        let mut cli = Command::new("/bin/sh");
        cli.args([
            "-c",
            "printf '%s\n' \"$1\"; printf 'secreto de prueba' >&2; exit 1",
            "cli",
            &serde_json::json!({"type":"turn.failed","error":{"message": mensaje}}).to_string(),
        ]);
        let error =
            ejecutar_cli(&mut cli, &salida, None, &cancelar, Duration::from_secs(3)).unwrap_err();
        assert!(error.contains(causa), "{error}");
        assert!(!error.contains("secreto"));
    }
}

#[cfg(unix)]
#[test]
fn cancela_el_cli_activo_y_aplica_el_plazo() {
    let temporal = Temporal::nuevo().unwrap();
    let salida = temporal.0.join("resumen.md");
    let activo = temporal.0.join("activo");
    let cancelar = AtomicBool::new(false);
    thread::scope(|grupo| {
        let hilo = grupo.spawn(|| {
            let mut cli = Command::new("/bin/sh");
            cli.args(["-c", "touch \"$1\"; sleep 20 & wait", "cli"])
                .arg(&activo);
            ejecutar_cli(&mut cli, &salida, None, &cancelar, Duration::from_secs(10))
        });
        let inicio = Instant::now();
        while !activo.exists() {
            assert!(inicio.elapsed() < Duration::from_secs(3));
            thread::sleep(Duration::from_millis(10));
        }
        cancelar.store(true, Ordering::SeqCst);
        assert_eq!(hilo.join().unwrap(), Err(CANCELADA.into()));
        assert!(inicio.elapsed() < Duration::from_secs(5));
    });
    cancelar.store(false, Ordering::SeqCst);
    let error = ejecutar_cli(
        Command::new("/bin/sh").args(["-c", "sleep 20 & wait"]),
        &salida,
        None,
        &cancelar,
        Duration::from_millis(50),
    )
    .unwrap_err();
    assert!(error.contains("límite de tiempo"));
}

#[test]
fn salida_completa_tiene_tope_sin_recorte() {
    let temporal = Temporal::nuevo().unwrap();
    let salida = temporal.0.join("resumen.md");
    let texto = "x".repeat(1024 * 1024);
    fs::write(&salida, &texto).unwrap();
    assert_eq!(leer_resumen(&salida, true).unwrap(), texto);
    fs::write(&salida, texto + "x").unwrap();
    assert_eq!(
        leer_resumen(&salida, true).unwrap_err(),
        "La salida del agente supera 1 MB."
    );
    assert!(leer_resumen(&salida, false).is_ok());
}
