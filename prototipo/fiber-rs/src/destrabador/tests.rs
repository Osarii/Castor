use super::*;
use crate::{evidence::EvidenciaCorrida, fases_git::FaseWorktree, misiones_activas::MisionesActivas,
    objetivos::{NuevoObjetivo, EstadoTarea}, objetivos_store::{ObjetivosStore, StorePorOperacion}, runner::EjecutorMision,
    safe_git::git_seguro};
use serde_json::{json, Value};
use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}};

struct Caso {
    data: std::path::PathBuf,
    fase: FaseWorktree,
    id: String,
}
impl Caso {
    fn nuevo(criterio: &str) -> Self {
        let data = std::env::temp_dir().join(format!("destrabador-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        fs::create_dir(repo.join("app-recursos")).unwrap();
        fs::write(repo.join("app-recursos/01.m4a"), [0, 1, 2, 255]).unwrap();
        fs::write(repo.join("package.json"), r#"{"scripts":{"quimera:dev":"bun arranque.ts"}}"#).unwrap();
        git_seguro(&repo, &["add", "."]).unwrap();
        git_seguro(&repo, &["commit", "-m", "Recursos de la fase"]).unwrap();
        let base = crate::safe_git::head_sha(&repo).unwrap();
        let run = uuid::Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        fs::write(fase.ruta().join("candidato.txt"), "parcial").unwrap();
        let checkpoint = crate::fase_silencio::conservar(&data, &fase, false).unwrap().unwrap();
        let entrada: NuevoObjetivo = serde_json::from_value(json!({
            "solicitud_id":uuid::Uuid::new_v4().to_string(), "titulo":"Vela", "tareas":[{
                "id":"fase-1", "criterio":criterio, "variantes":[{"agente":"codex","manifiesto":{
                    "schema":"orchestor.mission/v1","objective":criterio,
                    "project":{"id":"vela","repo":repo,"base_commit":base},
                    "assignments":[{"id":"a","agent":"codex","write_scope":["candidato.txt"]}],
                    "authorized_files":["candidato.txt"]
                }}]
            }]
        })).unwrap();
        let mut o = entrada.construir();
        let t = &mut o.tareas[0];
        t.estado = EstadoTarea::EnCurso;
        t.intentos = 1;
        t.intentos_agente = 1;
        t.mision = Some(run.clone());
        t.historial_misiones.push(run);
        t.checkpoint = Some(checkpoint);
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&o).unwrap();
        Self { data, fase, id: o.id }
    }
    fn store(&self) -> StorePorOperacion { StorePorOperacion::nuevo(self.data.clone()) }
    fn detener(&self, motivo: &str) {
        self.store().cambiar(&self.id, "prueba_fallo", &mut |o| {
            o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
            o.tareas[0].motivo = motivo.into();
            Ok(())
        }).unwrap();
    }
    fn objetivo(&self) -> Objetivo { self.store().obtener(&self.id).unwrap() }
    fn procesar(&self, doble: &Doble) -> bool {
        procesar(&mut self.store(), doble, &self.data, &MisionesActivas::nueva(1), &self.id).unwrap()
    }
}
impl Drop for Caso {
    fn drop(&mut self) {
        for f in crate::fases_git::listar_fases(&self.data) { f.eliminar_todo(&self.data); }
        let _ = fs::remove_dir_all(&self.data);
    }
}

struct Doble {
    propuesta: Propuesta,
    llamadas: AtomicUsize,
    comprobar: fn(&Value),
    verificar_copia: bool,
}
impl Doble {
    fn nuevo(propuesta: Propuesta) -> Self {
        Self { propuesta, llamadas: AtomicUsize::new(0), comprobar: |_| {}, verificar_copia: false }
    }
}
impl EjecutorMision for Doble {
    fn destrabador_disponible(&self) -> bool { true }
    fn diagnosticar_bloqueo(&self, _: &ManifiestoMision, _: &Configuracion, entrada: &Value,
        _: &str, _: &[Option<String>; 3]) -> Result<Propuesta, String> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        (self.comprobar)(entrada);
        Ok(self.propuesta.clone())
    }
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { unreachable!() }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        assert!(self.verificar_copia);
        let repo = Path::new(&m.project.repo);
        assert_eq!(fs::read(repo.join("libros/01.m4a")).unwrap(), [0, 1, 2, 255]);
        assert_eq!(fs::read_to_string(repo.join("candidato.txt")).unwrap(), "parcial");
        assert!(ruta_autorizada("libros/01.m4a", &m.authorized_files));
        crate::evidence::SnapshotAuditoria::capturar(repo, &m.project.base_commit, &m.authorized_files)?;
        Ok(serde_json::from_value(json!({
            "run_id":run,"project_id":m.project.id,"mode":"mission","status":"VERIFIED",
            "objective":m.objective,"changed_files":["candidato.txt","libros/01.m4a"],
            "provider_invocations":1,"receipts":[],"audit_verdict":"PASS"
        })).unwrap())
    }
}
fn propuesta(acciones: Vec<Accion>) -> Propuesta {
    Propuesta { culpa:Culpa::Proyecto, diagnostico:"Falta un recurso exigido".into(), acciones, aviso_persona:String::new() }
}
fn ajuste(texto: &str, rutas: &[&str]) -> Accion {
    Accion::Ajuste { texto:texto.into(), alcance_extra:rutas.iter().map(|s| s.to_string()).collect() }
}
fn copia(desde: &str, hacia: &str) -> Accion { Accion::CopiarRecurso { desde:desde.into(), hacia:hacia.into() } }

#[test]
fn binario_se_copia_despues_de_validar_checkpoint_y_antes_del_implementador() {
    let caso = Caso::nuevo("Entregar libros/01.m4a y candidato.txt");
    caso.detener("El criterio no se puede cumplir: falta libros/01.m4a");
    let mut doble = Doble::nuevo(propuesta(vec![copia("app-recursos/01.m4a","libros/01.m4a"), ajuste("Copia el audio exigido", &["libros/01.m4a"])]));
    doble.verificar_copia = true;
    assert!(caso.procesar(&doble));
    let o = caso.objetivo();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(!caso.fase.ruta().join("libros/01.m4a").exists());
    assert!(crate::autonomia::paso_objetivo(&mut caso.store(), &doble, &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap());
    assert_eq!(caso.objetivo().tareas[0].estado, EstadoTarea::Verificada);
    assert_eq!(doble.llamadas.load(Ordering::SeqCst), 1);
}

#[test]
fn corrige_ajuste_anterior_segun_criterio() {
    let caso = Caso::nuevo("Solo aceptar 127.0.0.1");
    caso.store().cambiar(&caso.id, "ajuste_anterior", &mut |o| {
        o.tareas[0].destrabador.ajuste_anterior = Some("Permite 0.0.0.0".into()); Ok(())
    }).unwrap();
    caso.detener("FAILED: el auditor rechaza aceptar 0.0.0.0");
    let mut doble = Doble::nuevo(propuesta(vec![ajuste("Corrige el ajuste anterior: solo acepta 127.0.0.1", &[])]));
    doble.comprobar = |entrada| {
        assert_eq!(entrada["ajuste_anterior"], "Permite 0.0.0.0");
        assert_eq!(entrada["criterio"], "Solo aceptar 127.0.0.1");
        assert!(REGLAS.contains("gana el plan"));
    };
    assert!(caso.procesar(&doble));
    let texto = caso.objetivo().tareas[0].ajuste_proximo_intento.clone().unwrap().texto;
    assert!(texto.contains("solo acepta 127.0.0.1"));
}

#[test]
fn arranque_fallido_amplia_archivo_exigido_por_package() {
    let caso = Caso::nuevo("El arranque integrado funciona");
    caso.detener("FAILED: ARRANQUE_FALLIDO: falta arranque.ts");
    let mut doble = Doble::nuevo(propuesta(vec![ajuste("Crea arranque.ts requerido por quimera:dev", &["arranque.ts"])]));
    doble.comprobar = |entrada| assert!(entrada["documentos"]["package.json"].as_str().unwrap().contains("bun arranque.ts"));
    assert!(caso.procesar(&doble));
    let o = caso.objetivo();
    assert!(o.tareas[0].ajuste_proximo_intento.as_ref().unwrap().alcance.as_ref().unwrap().contains(&"arranque.ts".into()));
}

#[test]
fn motor_deja_aviso_y_no_aplica_acciones() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    caso.detener("BLOQUEO: git falló con código 69 por licencia de Xcode");
    let mut p = propuesta(vec![ajuste("Cambia candidato.txt", &[])]);
    p.culpa = Culpa::Motor;
    p.aviso_persona = "Aceptar licencia de Xcode".into();
    let doble = Doble::nuevo(p);
    assert!(!caso.procesar(&doble));
    let o = caso.objetivo();
    assert!(o.tareas[0].ajuste_proximo_intento.is_none());
    assert!(o.avisos.iter().any(|a| a.contains("Aceptar licencia")));
}

#[test]
fn rechaza_dependencias_escapes_y_sobrescrituras() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    let o = caso.objetivo();
    let m = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    for ruta in ["Cargo.toml","package.json","ENCARGO.md","/tmp/fuera","../fuera","src/../../fuera"] {
        assert!(propuesta(vec![ajuste("Ampliar", &[ruta])]).validar(&o,0,&m,caso.fase.ruta()).is_err(), "{ruta}");
    }
    for desde in ["../01.m4a","/tmp/01.m4a"] {
        assert!(propuesta(vec![ajuste("Copiar", &[]),copia(desde,"candidato.txt")]).validar(&o,0,&m,caso.fase.ruta()).is_err());
    }
    assert!(propuesta(vec![ajuste("Copiar", &[]),copia("app-recursos/01.m4a","candidato.txt")]).validar(&o,0,&m,caso.fase.ruta()).is_err());
    #[cfg(unix)] {
        std::os::unix::fs::symlink(&caso.fase.repo, caso.fase.ruta().join("enlace")).unwrap();
        assert!(propuesta(vec![ajuste("Copiar", &["libros/01.m4a"]),copia("enlace/app-recursos/01.m4a","libros/01.m4a")]).validar(&o,0,&m,caso.fase.ruta()).is_err());
    }
}

#[test]
fn tercer_incidente_deja_aviso_sin_invocar_y_no_repite_incidente() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    let doble = Doble::nuevo(Propuesta { culpa:Culpa::Entorno, diagnostico:"Fallo externo".into(), acciones:vec![], aviso_persona:"Revisar entorno".into() });
    for n in 1..=3 {
        caso.detener(&format!("BLOQUEO: fallo externo {n}"));
        assert!(!caso.procesar(&doble));
        assert!(!caso.procesar(&doble));
    }
    assert_eq!(doble.llamadas.load(Ordering::SeqCst),2);
    assert!(caso.objetivo().avisos.iter().any(|a| a.contains("agotaron las intervenciones")));
}

#[test]
fn desactivado_conserva_estado_y_no_invoca() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    caso.detener("FAILED: criterio incumplido");
    caso.store().cambiar(&caso.id, "configurar", &mut |o| { o.politica.destrabador.activado = false; Ok(()) }).unwrap();
    let antes = caso.objetivo();
    let doble = Doble::nuevo(propuesta(vec![ajuste("Reparar", &[])]));
    assert!(!caso.procesar(&doble));
    assert_eq!(caso.objetivo(), antes);
    assert_eq!(doble.llamadas.load(Ordering::SeqCst),0);
}

#[test]
fn cuatro_rondas_distintas_cancelan_la_mision_activa_antes_de_diagnosticar() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    let m: ManifiestoMision = serde_json::from_value(caso.objetivo().tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let doble = Doble::nuevo(propuesta(vec![ajuste("Completa el criterio", &[])]));
    let misiones = MisionesActivas::nueva(1);
    let reserva = misiones.reservar_fase("vela", &caso.fase.run_id).unwrap();
    for ronda in 1..=3 {
        for _ in 0..2 {
            crate::registro_fallos::registrar_reparacion(&caso.data, &caso.fase.run_id, &m, &m.assignments[0],
                "AUDITOR_REPAIR: [error] candidato.txt: falta completar", 0, ronda);
        }
        procesar(&mut caso.store(), &doble, &caso.data, &misiones, &caso.id).unwrap();
        assert!(!reserva.cancelar.load(Ordering::SeqCst));
    }
    crate::registro_fallos::registrar_reparacion(&caso.data, &caso.fase.run_id, &m, &m.assignments[0],
        "AUDITOR_REPAIR: [error] candidato.txt: sigue incompleto", 0, 4);
    procesar(&mut caso.store(), &doble, &caso.data, &misiones, &caso.id).unwrap();
    assert!(reserva.cancelar.load(Ordering::SeqCst));
    assert_eq!(doble.llamadas.load(Ordering::SeqCst),0);
    drop(reserva);
    caso.detener("Misión cancelada por el operador");
    assert!(caso.procesar(&doble));
    assert_eq!(doble.llamadas.load(Ordering::SeqCst),1);
}

#[test]
fn no_amplia_el_alcance_de_otra_fase_activa() {
    let caso = Caso::nuevo("Entregar candidato.txt");
    let mut o = caso.objetivo();
    let m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let mut otra = o.tareas[0].clone();
    otra.entrada.id = "fase-2".into();
    otra.entrada.variantes[0].manifiesto["authorized_files"] = json!(["libros/**"]);
    otra.entrada.variantes[0].manifiesto["assignments"][0]["write_scope"] = json!(["libros/**"]);
    o.tareas.push(otra);
    assert!(propuesta(vec![ajuste("Ampliar", &["libros/01.m4a"])]).validar(&o, 0, &m, caso.fase.ruta()).is_err());
}

#[test]
fn salida_json_estricta_rechaza_campos_y_tipos_desconocidos() {
    assert!(serde_json::from_value::<Propuesta>(json!({
        "culpa":"proyecto","diagnostico":"falta algo","aviso_persona":"","acciones":[{"tipo":"volver_a_auditar"}]
    })).is_ok());
    assert!(serde_json::from_value::<Propuesta>(json!({
        "culpa":"proyecto","diagnostico":"falta algo","aviso_persona":"","acciones":[{"tipo":"volver_a_auditar","comando":"rm"}]
    })).is_err());
    assert!(serde_json::from_value::<Propuesta>(json!({
        "culpa":"proyecto","diagnostico":"falta algo","aviso_persona":"","acciones":[{"tipo":"ejecutar_comando"}]
    })).is_err());
}
