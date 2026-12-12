//! Integración sin red: solo agentes, auditor y gestor son dobles deterministas.
use fiber_rs::{agents::{ConfigAgentes, EjecutorAgentes}, evidence::SnapshotAuditoria,
    fases_git::FaseWorktree, isolation::{Aislamiento, SolicitudAislada, SalidaAislada},
    mission::ManifiestoMision, objetivos::{NuevoObjetivo, EstadoTarea},
    objetivos_store::{JsonObjetivosStore, ObjetivosStore}, runner::EjecutorMision,
    safe_git::{git_seguro, head_sha, inicializar_repo_desechable}};
use instalador_rs::{ComandoInstalacion, EjecutorComando, OpcionesInstalacion, SalidaComando};
use serde_json::json;
use std::{fs, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}}};
#[path = "e2e_motor_objetivo.rs"]
mod objetivo;
#[path = "e2e_motor_regresiones.rs"]
mod regresiones;
#[path = "e2e_motor_continuidad.rs"]
mod continuidad;

struct Gestor(Arc<AtomicUsize>);
impl EjecutorComando for Gestor {
    fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
        assert!(c.comando.contains("--ignore-scripts"));
        self.0.fetch_add(1, Ordering::SeqCst);
        let p: serde_json::Value = serde_json::from_slice(&fs::read(c.repo.join("package.json")).unwrap()).unwrap();
        fs::write(c.repo.join("bun.lock"), p.to_string()).unwrap();
        for campo in ["dependencies", "devDependencies"] {
            for nombre in p[campo].as_object().into_iter().flat_map(|o| o.keys()) {
                let dir = c.repo.join("node_modules").join(nombre);
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("index.js"), "export default {};\n").unwrap();
            }
        }
        Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
    }
}

struct Agentes { numero: usize, pedir: bool }
impl Aislamiento for Agentes {
    fn nombre(&self) -> &'static str { "e2e-determinista-sin-red" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let prompt = sol.args.last().cloned().unwrap_or_default();
        let archivo = format!("src/fase{}.ts", self.numero);
        let prueba = format!("tests/fase{}.test.ts", self.numero);
        let mut archivos = vec![archivo.clone(), prueba.clone()];
        if matches!(self.numero, 6 | 7) { archivos.push("quimera.arranque.json".into()); }
        let texto = if prompt.starts_with("Genera el plan") {
            json!({"result":json!({"instrucciones_por_agente":{"codex-1":"Implementa la fase de Mini Tickets"}}).to_string()}).to_string()
        } else if sol.programa == "fake-codex" {
            let reparando = sol.cwd.join(&prueba).exists();
            assert!(prompt.contains(fiber_rs::dependencias_stack::CONSIGNA));
            assert!(sol.cwd.join("node_modules/react/index.js").is_file());
            if self.pedir && !sol.cwd.join("node_modules/zod/index.js").is_file() {
                return Ok(SalidaAislada { exit_code: 0, stdout: "NECESITA_DEPENDENCIA: zod".into(), stderr: String::new() });
            }
            fs::create_dir_all(sol.cwd.join("src")).unwrap();
            fs::write(sol.cwd.join(&archivo), format!("export const fase{} = {};\n", self.numero, self.numero)).unwrap();
            fs::create_dir_all(sol.cwd.join("tests")).unwrap();
            fs::write(sol.cwd.join(&prueba), format!("import {{ test, expect }} from 'bun:test';\nimport {{ mkdirSync, writeFileSync }} from 'node:fs';\nimport {{ fase{0} }} from '../src/fase{0}';\ntest('Mini Tickets fase {0}', () => {{ expect(fase{0}).toBe({0}); mkdirSync('coverage', {{ recursive: true }}); writeFileSync('coverage/resultado.json', '{{}}'); }});\n", self.numero)).unwrap();
            if self.numero == 4 || self.numero == 5 {
                fs::write(sol.cwd.join(&prueba), format!("import {{ test, expect }} from 'bun:test';\ntest('procesos sobrantes', () => {{ const p = Bun.spawn(['/bin/sleep', '60'], {{ stdout: 'ignore', stderr: 'ignore' }}); p.unref(); expect({}).toBe(4); }});\n", self.numero)).unwrap();
            }
            if matches!(self.numero, 6 | 7) {
                let campo = if self.numero == 6 { "comando" } else { "inventado" };
                fs::write(sol.cwd.join("quimera.arranque.json"), json!({campo:"bun dev", "requisitos_sistema":[],"endpoints":[]}).to_string()).unwrap();
            }
            if self.numero == 8 {
                fs::write(sol.cwd.join(&prueba), r#"import { test, expect } from 'bun:test';
test('loopback HTTP permitido y red externa denegada', async () => {
  const servidor = Bun.serve({ hostname: '127.0.0.1', port: 0, fetch: () => new Response('local') });
  try { expect(await (await fetch(`http://127.0.0.1:${servidor.port}`)).text()).toBe('local'); }
  finally { servidor.stop(true); }
  let temporizador;
  try {
    const resultado = await Promise.race([
      Bun.connect({ hostname: '1.1.1.1', port: 80, socket: { data() {}, open(s) { s.end(); } } }).then(() => 'conectado', () => 'denegado'),
      new Promise(r => { temporizador = setTimeout(() => r('timeout'), 1000); })
    ]);
    expect(resultado).toBe('denegado');
  } finally { clearTimeout(temporizador); }
});
"#).unwrap();
            }
            if self.numero == 9 {
                let intento = fs::read_to_string(sol.cwd.join(&archivo)).unwrap_or_default();
                fs::write(sol.cwd.join(&archivo), format!("{intento}// reparación {}\n", uuid::Uuid::new_v4())).unwrap();
                let codigo = if reparando { "EADDRINUSE" } else { "EACCES" };
                fs::write(sol.cwd.join(&prueba), format!("import {{ test }} from 'bun:test'; test('arranque', () => {{ throw new Error('{codigo}: tests/arranque.test.ts:12:4'); }});\n")).unwrap();
            }
            // Los dos intentos se rechazan y restauran sin perder el código permitido.
            fs::write(sol.cwd.join("bun.lock"), "lock del agente").unwrap();
            fs::write(sol.cwd.join("package.json"), "{}").unwrap();
            json!({"changed_files":archivos}).to_string()
        } else if prompt.contains("Audita ciclo") {
            assert!(!prompt.contains("lock del agente"));
            if self.numero == 6 { assert!(prompt.contains(fiber_rs::arranque_proyecto::AVISO_COMANDO_RAIZ), "{prompt}"); }
            if self.numero == 7 {
                assert!(prompt.contains("campos desconocidos en la raíz: inventado"), "{prompt}");
                assert!(prompt.contains(fiber_rs::arranque_proyecto::CONTRATO_ARRANQUE), "{prompt}");
                return Ok(SalidaAislada { exit_code:0, stdout:json!({"result":json!({"verdict":"REPAIR","findings":[{"file":"quimera.arranque.json","severity":"medium","message":format!("campos desconocidos en la raíz: inventado. {}",fiber_rs::arranque_proyecto::CONTRATO_ARRANQUE)}],"reviewed_files":[archivo, prueba, "quimera.arranque.json"]}).to_string()}).to_string(), stderr:String::new() });
            }
            json!({"result":json!({"verdict":"PASS","comparacion_fase":"El código y la prueba de la fase coinciden con el plan; Bun verificó el resultado y el diff conserva las dependencias del arranque.","findings":[],"reviewed_files":archivos}).to_string()}).to_string()
        } else if Path::new(&sol.programa).file_name().and_then(|n| n.to_str()) == Some("bun") {
            assert!(!sol.permitir_red);
            assert!(!sol.args.iter().any(|a| a == "install"));
            assert!(sol.cwd.join("node_modules/react/index.js").is_file());
            if matches!(self.numero, 4 | 5 | 8) {
                if self.numero != 8 { assert_eq!(sol.modo, fiber_rs::isolation::ModoAislamiento::ProyectoPrivado); }
                assert!(sol.limpiar_descendientes);
                assert!(!sol.permitir_llavero_agy);
                return fiber_rs::isolation::aislamiento_nativo().ejecutar(sol);
            }
            let salida = std::process::Command::new(&sol.programa).args(&sol.args).current_dir(&sol.cwd)
                .env_clear().env("HOME", sol.cwd.join(".fiber-tmp")).env("TMPDIR", sol.cwd.join(".fiber-tmp"))
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .output().map_err(|e| e.to_string())?;
            return Ok(SalidaAislada { exit_code:salida.status.code().unwrap_or(1), stdout:String::from_utf8_lossy(&salida.stdout).into_owned(), stderr:String::from_utf8_lossy(&salida.stderr).into_owned() });
        } else { return Err(format!("Comando inesperado: {} {:?}", sol.programa, sol.args)); };
        Ok(SalidaAislada { exit_code: 0, stdout: texto, stderr: String::new() })
    }
}

fn manifiesto(repo: &Path, base: &str, numero: usize) -> ManifiestoMision {
    let mut m: ManifiestoMision = serde_json::from_value(json!({"schema":"orchestor.mission/v1",
        "project":{"id":"mini-tickets","repo":repo,"base_commit":base,"test_command":"bun test"},
        "objective":"Mini Tickets: Bun + Vite + React + TypeScript, tres fases verificables",
        "supervisor":"claude","auditor":"claude",
        "assignments":[{"id":"codex-1","agent":"codex","write_scope":[format!("src/fase{numero}.ts"),format!("tests/fase{numero}.test.ts")]}],
        "authorized_files":[format!("src/fase{numero}.ts"),format!("tests/fase{numero}.test.ts")],
        "budget":{"max_provider_invocations":6,"max_repairs":1,"timeout_per_invocation_ms":30000}
    })).unwrap();
    if matches!(numero, 6 | 7) {
        m.assignments[0].write_scope.push("quimera.arranque.json".into());
        m.authorized_files.push("quimera.arranque.json".into());
    }
    if numero == 9 { let budget = m.budget.as_mut().unwrap(); budget.max_repairs = Some(4); budget.max_provider_invocations = 12; }
    m
}

fn ejecutar(repo: &Path, data: &Path, numero: usize, pedir: bool, permisos: Option<fiber_rs::permisos::ModoPermisos>) -> Result<(FaseWorktree, fiber_rs::evidence::EvidenciaCorrida), String> {
    let base = head_sha(repo)?;
    let run = uuid::Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(data, repo, &run, &base)?;
    fiber_rs::dependencias_stack::reutilizar_modulos_principal(fase.ruta())?;
    let cfg = ConfigAgentes { claude_bin:"fake-claude".into(), codex_bin:"fake-codex".into(), agy_bin:"fake-agy".into(),
        home_dir:data.join("home"), codex_home:data.join("codex"), claude_config_dir:data.join("claude"), agy_home:data.join("agy"),
        worktree:fase.ruta().to_owned(), permitir_llavero_agy:false };
    let mut m = manifiesto(fase.ruta(), &base, numero);
    m.turno.permisos = permisos;
    let ev = EjecutorAgentes::nuevo(cfg, m, vec!["bun".into(), "test".into()], false, Arc::new(Agentes { numero, pedir }))
        .con_directorio_actividad(Some(data.to_owned())).ejecutar(&run, "mini-tickets", "Mini Tickets", &Arc::new(AtomicBool::new(false)))?;
    Ok((fase, ev))
}

fn resolver_zod(repo: &Path, data: &Path, opciones: &OpcionesInstalacion) {
    let m = manifiesto(repo, &head_sha(repo).unwrap(), 2);
    let entrada: NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4(),"titulo":"Mini Tickets",
        "politica":{"modo":"supervisado","intentos_totales":2,"intentos_por_agente":2,"sustituciones":0,"estancamiento":2},
        "tareas":[{"id":"fase-2","criterio":"Zod valida tickets","variantes":[{"agente":"codex","manifiesto":m}]}]})).unwrap();
    let mut o = entrada.construir();
    o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
    o.tareas[0].motivo = "NECESITA_DEPENDENCIA: zod".into();
    let mut store = JsonObjetivosStore::abrir(&data.join("objetivos")).unwrap();
    store.crear(&o).unwrap();
    let res = crate::instalador_faltante::resolver_con_opciones(&mut store, &o, opciones).unwrap();
    assert_eq!(res.tareas[0].estado, EstadoTarea::Pendiente, "{}", res.tareas[0].motivo);
}

struct Informe { pasos: Vec<String>, fallos: Vec<String>, ruta: PathBuf }
impl Informe {
    fn caso(&mut self, nombre: &str, f: impl FnOnce()) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(()) => self.pasos.push(format!("PASS · {nombre}")),
            Err(e) => {
                let causa = e.downcast_ref::<String>().map(String::as_str).or_else(|| e.downcast_ref::<&str>().copied()).unwrap_or("pánico sin texto");
                self.fallos.push(format!("FAIL · {nombre}: {causa}"));
            }
        }
        let texto = format!("Encargo 79 · motor real sin internet, loopback en pruebas\n{}\n{}\n{} fallas\n", self.pasos.join("\n"), self.fallos.join("\n"), self.fallos.len());
        fs::write(&self.ruta, texto).unwrap();
    }
}

#[test]
#[ignore = "punta a punta determinista: zsh prototipo/scripts/e2e-motor.sh"]
fn e2e_motor() {
    let raiz = std::env::temp_dir().join(format!("quimera-e2e-motor-{}", uuid::Uuid::new_v4()));
    let repo = raiz.join("repo"); let data = raiz.join("data");
    inicializar_repo_desechable(&repo).unwrap(); fs::create_dir_all(&data).unwrap();
    let mut informe = Informe { pasos: vec![], fallos: vec![], ruta: std::env::var_os("QUIMERA_E2E_INFORME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("e2e-motor.txt")) };
    let llamadas = Arc::new(AtomicUsize::new(0));
    let opciones = OpcionesInstalacion::con_ejecutor(Gestor(llamadas.clone()));
    let texto = json!({"dependencias":[{"nombre":"react","version":"^19.0.0"},{"nombre":"vite","version":"^6.0.0","desarrollo":true},{"nombre":"typescript","version":"^5.0.0","desarrollo":true}],
        "fases":(1..=3).map(|n| json!({"id":n.to_string(),"titulo":format!("Mini Tickets {n}"),"area":"otro","detalle":"Código y pruebas","objetivo":"Implementar tickets",
            "archivos":[format!("src/fase{n}.ts"),format!("tests/fase{n}.test.ts")],"pasos":["Implementar"],"criterios":["Pruebas pasan"],"pruebas":["bun test"],"comando_pruebas":"bun test"})).collect::<Vec<_>>()});
    informe.caso("dependencia git+ rechazada antes de fase 1", || {
        let mut invalido = texto.clone(); invalido["dependencias"][0]["version"] = json!("git+https://malicioso.invalid/x");
        assert!(fiber_rs::plan_stack::leer(&invalido.to_string()).is_err());
        assert_eq!(llamadas.load(Ordering::SeqCst), 0);
    });
    informe.caso("planificación e instalación previa con commit propio", || {
        let plan = fiber_rs::plan_stack::leer(&texto.to_string()).unwrap();
        fiber_rs::plan_stack::validar_con_contexto(&plan, &repo, None).unwrap();
        crate::instalador_plan::instalar_con_opciones(&repo, &plan, &opciones).unwrap();
        assert_eq!(git_seguro(&repo, &["log","-1","--format=%s"]).unwrap(), "Dependencias del proyecto");
        assert_eq!(llamadas.load(Ordering::SeqCst), 1);
    });
    for numero in 1..=3 {
        informe.caso(&format!("fase {numero}: Fiber → snapshot → integración VERIFIED; coverage y escrituras de dependencias"), || {
            let (mut fase, mut ev) = ejecutar(&repo, &data, numero, numero == 2, None).unwrap();
            if numero == 2 {
                assert_eq!(ev.error.as_deref(), Some("NECESITA_DEPENDENCIA: zod"));
                fase.eliminar_todo(&data);
                resolver_zod(&repo, &data, &opciones);
                (fase, ev) = ejecutar(&repo, &data, numero, true, None).unwrap();
            }
            assert_eq!(ev.status, "VERIFIED", "{ev:?}");
            let snapshot: SnapshotAuditoria = serde_json::from_value(ev.extra["audit_snapshot"].clone()).unwrap();
            fs::create_dir_all(fase.ruta().join("coverage")).unwrap();
            fs::write(fase.ruta().join("coverage/resultado.json"), "{}").unwrap();
            snapshot.exigir(fase.ruta(), &[format!("src/fase{numero}.ts"), format!("tests/fase{numero}.test.ts")]).unwrap();
            assert!(fs::read_to_string(fase.ruta().join("package.json")).unwrap().contains("react"));
            let commit = fase.confirmar("Fase Mini Tickets verificada").unwrap();
            assert_eq!(git_seguro(fase.ruta(), &["rev-parse", "HEAD^{tree}"]).unwrap(), snapshot.arbol);
            git_seguro(&repo, &["merge", "--ff-only", &commit]).unwrap();
            fase.eliminar_todo(&data);
        });
    }
    informe.caso("instalaciones solo fuera de fases y árbol final limpio", || {
        assert_eq!(llamadas.load(Ordering::SeqCst), 2);
        for n in 1..=3 { assert!(repo.join(format!("src/fase{n}.ts")).is_file()); }
        assert!(git_seguro(&repo, &["status", "--porcelain"]).unwrap().is_empty());
    });
    informe.caso("objetivo persistente: despacho, pausa por zod, reintento único y compuerta de integración reales hasta VERIFIED", || objetivo::recorrer(&raiz, &texto));
    informe.caso("pruebas con permisos Medio y descendientes: salida 0 sigue con aviso, salida 1 falla", || regresiones::procesos(&repo, &data));
    informe.caso("contrato de arranque: comando raíz no bloquea; inventado da reparación precisa", || regresiones::contrato(&repo, &data));
    informe.caso("pruebas: HTTP en 127.0.0.1:0 permitido y conexión externa denegada", || regresiones::loopback(&repo, &data));
    informe.caso("reparación: causa repetida detiene la fase sin tercera reparación", || regresiones::bucle(&repo, &data));
    informe.caso("fallos, bucle, cuota y cierre: la siguiente corrida conserva el candidato", || continuidad::recorrer(&raiz));
    let _ = fs::remove_dir_all(raiz);
    assert!(informe.fallos.is_empty(), "{}", informe.fallos.join("\n"));
}
