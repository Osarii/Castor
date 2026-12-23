mod comun;
use automatas_rs::*;
use serde_json::{Value, json};
use std::{
    fs,
    sync::{
        Arc, Barrier,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

struct Agente(AtomicUsize);
impl Ejecutor for Agente {
    fn correr(&self, _: &Paso, _: &str, _: &AtomicBool) -> Result<String, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok("texto crudo".into())
    }
}

fn archivo(carpeta: &std::path::Path, nombre: &str, contenido: &str) -> Value {
    json!({"tipo":"archivo","id":"archivo","carpeta":carpeta,"nombre":nombre,"contenido":contenido})
}
fn agente(carpeta: &std::path::Path, id: &str) -> Value {
    json!({"tipo":"agente","id":id,"agente":"codex","instruccion":"Hola","carpeta":carpeta})
}
fn guardar(
    almacen: &Almacen,
    carpeta: &std::path::Path,
    pasos: Vec<Value>,
    disparador: Disparador,
) -> Automatizacion {
    let mut entrada = comun::entrada(carpeta.to_owned(), disparador);
    entrada.pasos = serde_json::from_value(json!(pasos)).unwrap();
    almacen.guardar(entrada, 1000).unwrap()
}
fn correr(
    almacen: &Almacen,
    a: &Automatizacion,
    c: Corrida,
    reloj: i64,
    agente: &Agente,
) -> Corrida {
    let c = ejecutar_con(a, agente, c, &AtomicBool::new(false), || reloj, |_| {});
    if c.estado == Estado::EsperaAprobacion {
        almacen.guardar_punto(a, &c).unwrap();
    }
    almacen.terminar(c.clone()).unwrap();
    c
}
fn manual(almacen: &Almacen, a: &Automatizacion, instante: i64) -> Corrida {
    almacen.iniciar_manual(&a.id, instante).unwrap().1
}
fn aprobar(almacen: &Almacen, c: &Corrida, momento: i64) -> (Automatizacion, Corrida) {
    let s = c.solicitud.as_ref().unwrap();
    almacen.aprobar(&s.id, &s.huella, momento).unwrap()
}
fn carpeta(d: &comun::Datos) -> std::path::PathBuf {
    fs::canonicalize(&d.0).unwrap()
}

#[test]
fn sha256_y_nombres() {
    assert_eq!(
        huella(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    for nombre in [
        "", ".", "a..b", "a/b", "a\\b", ".oculto", "COM1.txt", "NUL", "AUX.md", "a\0b",
    ] {
        assert!(validar_nombre_archivo(nombre).is_err(), "{nombre}");
    }
    assert!(validar_nombre_archivo("resumen final.md").is_ok());
}

#[test]
fn solicitud_congelada_y_doble_aprobacion_simultanea() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Arc::new(Almacen::nuevo(&dir));
    let a = guardar(
        &almacen,
        &dir,
        vec![
            agente(&dir, "origen"),
            archivo(&dir, "resultado.txt", "{{pasos.origen.salida}}"),
        ],
        Disparador::Manual,
    );
    let f = Agente(AtomicUsize::new(0));
    let c = correr(&almacen, &a, manual(&almacen, &a, 1000), 1000, &f);
    let s = c.solicitud.unwrap();
    assert_eq!(s.accion.contenido, "texto crudo");
    assert!(!s.accion.destino.exists());
    assert!(almacen.aprobar(&s.id, "otra", 1001).is_err());
    assert_eq!(almacen.solicitudes().unwrap().len(), 1);
    let barrera = Barrier::new(2);
    let resultados = std::thread::scope(|grupo| {
        let h1 = grupo.spawn(|| {
            barrera.wait();
            almacen.aprobar(&s.id, &s.huella, 1001)
        });
        let h2 = grupo.spawn(|| {
            barrera.wait();
            almacen.aprobar(&s.id, &s.huella, 1001)
        });
        [h1.join().unwrap(), h2.join().unwrap()]
    });
    assert_eq!(resultados.iter().filter(|x| x.is_ok()).count(), 1);
    let (a, c) = resultados.into_iter().find_map(Result::ok).unwrap();
    assert_eq!(
        fs::read_to_string(&s.accion.destino).unwrap(),
        "texto crudo"
    );
    assert_eq!(correr(&almacen, &a, c, 1002, &f).estado, Estado::Lista);
    assert_eq!(f.0.load(Ordering::SeqCst), 1);
}

#[test]
fn reinicios_edicion_y_vueltas_anidadas() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let pasos = vec![
        agente(&dir, "inicio"),
        json!({"tipo":"repetir","id":"vuelta","lista":"{{disparador.items}}","pasos":[
            agente(&dir, "antes"), json!({"tipo":"condicion","id":"cond","reglas":[{"valor":"si","operador":"igual","comparar":"si"}],
                "si":[archivo(&dir, "{{elemento}}.txt","{{pasos.antes.salida}}/{{indice}}")],"no":[]}), agente(&dir, "despues")
        ]}),
        agente(&dir, "fin"),
    ];
    let a = guardar(&almacen, &dir, pasos, Disparador::Manual);
    let f = Agente(AtomicUsize::new(0));
    let mut c = manual(&almacen, &a, 1000);
    c.disparador = json!({"items":["uno","dos"]});
    let c = correr(&almacen, &a, c, 1000, &f);
    assert_eq!(f.0.load(Ordering::SeqCst), 2);
    let s = c.solicitud.clone().unwrap();
    assert_eq!(s.ruta, "vuelta/1/cond/si/archivo");
    let mut editada = comun::entrada(dir.clone(), Disparador::Manual);
    editada.id = Some(a.id.clone());
    almacen.guardar(editada, 1100).unwrap();
    almacen.pausar(&a.id, true, 1200).unwrap();
    drop(almacen);
    let almacen = Almacen::nuevo(&dir);
    assert!(almacen.recuperar(2000).unwrap().is_empty());
    assert_eq!(almacen.solicitudes().unwrap(), vec![s]);
    let (guardada, _) = aprobar(&almacen, &c, 2_000_000);
    assert_eq!(guardada.pasos, a.pasos);
    drop(almacen);
    let almacen = Almacen::nuevo(&dir);
    almacen.recuperar(2_001_000).unwrap();
    let (a, c) = almacen.recuperar_puntos(2_001_000).unwrap().pop().unwrap();
    let c = correr(&almacen, &a, c, 2_001_000, &f);
    let s = c.solicitud.as_ref().unwrap();
    assert_eq!(s.ruta, "vuelta/2/cond/si/archivo");
    assert_eq!(f.0.load(Ordering::SeqCst), 4);
    let (a, c) = aprobar(&almacen, &c, 2_002_000);
    let c = correr(&almacen, &a, c, 2_002_001, &f);
    assert_eq!(c.estado, Estado::Lista);
    assert_eq!(f.0.load(Ordering::SeqCst), 6);
    assert_eq!(
        fs::read_to_string(dir.join("uno.txt")).unwrap(),
        "texto crudo/1"
    );
    assert_eq!(
        fs::read_to_string(dir.join("dos.txt")).unwrap(),
        "texto crudo/2"
    );
}

#[test]
fn ejecutar_interrumpido_nunca_repite_y_borrar_anula() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let a = guardar(
        &almacen,
        &dir,
        vec![archivo(&dir, "a.txt", "hola")],
        Disparador::Manual,
    );
    let f = Agente(AtomicUsize::new(0));
    let mut c = correr(&almacen, &a, manual(&almacen, &a, 1000), 1000, &f);
    let s = c.solicitud.clone().unwrap();
    c.estado = Estado::Ejecutando;
    almacen.guardar_punto(&a, &c).unwrap();
    drop(almacen);
    let almacen = Almacen::nuevo(&dir);
    almacen.recuperar(2000).unwrap();
    assert!(almacen.recuperar_puntos(2000).unwrap().is_empty());
    assert!(almacen.aprobar(&s.id, &s.huella, 2000).is_err());
    assert!(!dir.join("a.txt").exists());
    assert_eq!(
        almacen.corridas(&a.id).unwrap()[0].error.as_deref(),
        Some("No sabemos si se hizo.")
    );
    let c = correr(&almacen, &a, manual(&almacen, &a, 3000), 3000, &f);
    let s = c.solicitud.unwrap();
    almacen.borrar(&a.id).unwrap();
    assert!(almacen.aprobar(&s.id, &s.huella, 3001).is_err());
    assert!(almacen.solicitudes().unwrap().is_empty());
}

#[test]
fn rechazo_cancelacion_vencimiento_y_tope() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let mut p = archivo(&dir, "a.txt", "hola");
    p["si_falla"] = json!("seguir");
    let a = guardar(
        &almacen,
        &dir,
        vec![p, agente(&dir, "fin")],
        Disparador::Intervalo { minutos: 5 },
    );
    let f = Agente(AtomicUsize::new(0));
    let mut corridas = Vec::new();
    for i in 0..5 {
        corridas.push(correr(
            &almacen,
            &a,
            manual(&almacen, &a, 1000 + i),
            1000 + i,
            &f,
        ));
    }
    assert!(almacen.iniciar_manual(&a.id, 2000).is_err());
    assert!(
        almacen
            .iniciar_programada(&a.proyecto_id, &a.id, 500_000)
            .unwrap()
            .is_none()
    );
    let s = corridas[0].solicitud.as_ref().unwrap();
    assert_eq!(
        almacen.rechazar(&s.id, 2000).unwrap().estado,
        Estado::Rechazada
    );
    assert_eq!(
        almacen
            .cancelar_espera(&corridas[1].id, 2000)
            .unwrap()
            .estado,
        Estado::Cancelada
    );
    assert!(
        almacen
            .iniciar_programada(&a.proyecto_id, &a.id, 500_000)
            .unwrap()
            .is_some()
    );
    assert_eq!(almacen.vencer(1004 + VIGENCIA).unwrap().len(), 3);
    assert_eq!(f.0.load(Ordering::SeqCst), 0);
    assert!(!dir.join("a.txt").exists());
}

#[test]
fn archivo_cambiado_enlaces_y_previsualizacion() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let destino = dir.join("a.txt");
    fs::write(&destino, "anterior").unwrap();
    let mut p = archivo(&dir, "a.txt", "{{disparador.texto}}");
    p["reemplazar"] = json!(true);
    let a = guardar(&almacen, &dir, vec![p], Disparador::Manual);
    let f = Agente(AtomicUsize::new(0));
    let mut c = manual(&almacen, &a, 1000);
    c.disparador = json!({"texto":"nuevo"});
    let mut prueba = c.clone();
    prueba.prueba = true;
    let prueba = ejecutar_con(&a, &f, prueba, &AtomicBool::new(false), || 1000, |_| {});
    assert_eq!(prueba.estado, Estado::Lista);
    assert!(prueba.solicitud.is_none());
    assert_eq!(fs::read_to_string(&destino).unwrap(), "anterior");
    let c = correr(&almacen, &a, c, 1000, &f);
    let s = c.solicitud.unwrap();
    assert_eq!(s.accion.anterior.as_deref(), Some("anterior"));
    fs::write(&destino, "externo").unwrap();
    assert!(almacen.aprobar(&s.id, &s.huella, 1001).is_err());
    assert_eq!(fs::read_to_string(&destino).unwrap(), "externo");
    assert!(Archivo::preparar(&dir, "grande.txt", "x".repeat(256 * 1024 + 1), false).is_err());
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let otro = dir.join("otro.txt");
        fs::write(&otro, "privado").unwrap();
        fs::remove_file(&destino).unwrap();
        symlink(&otro, &destino).unwrap();
        assert!(Archivo::preparar(&dir, "a.txt", "nuevo".into(), true).is_err());
        let enlace = dir.join("enlace");
        symlink(&dir, &enlace).unwrap();
        assert!(Archivo::preparar(&enlace, "x.txt", "nuevo".into(), false).is_err());
        let accion = Archivo::preparar(&dir, "libre.txt", "nuevo".into(), false).unwrap();
        symlink(&otro, dir.join("libre.txt")).unwrap();
        assert!(accion.ejecutar().is_err());
        assert_eq!(fs::read_to_string(&otro).unwrap(), "privado");
    }
}

#[test]
fn escritura_propia_no_dispara_ni_directa_ni_en_cadena() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let disparador = Disparador::Carpeta {
        carpeta: dir.clone(),
        extension: Some("txt".into()),
        subcarpetas: false,
    };
    let a = guardar(
        &almacen,
        &dir,
        vec![archivo(&dir, "a.txt", "propio")],
        disparador.clone(),
    );
    let b = guardar(
        &almacen,
        &dir,
        vec![archivo(&dir, "b.txt", "cadena")],
        disparador,
    );
    let f = Agente(AtomicUsize::new(0));
    for auto in [&a, &b] {
        assert!(
            almacen
                .revisar_disparador(auto, &Default::default(), 1000)
                .unwrap()
                .is_none()
        );
    }
    let c = correr(&almacen, &a, manual(&almacen, &a, 1000), 1000, &f);
    let (aa, c) = aprobar(&almacen, &c, 1001);
    correr(&almacen, &aa, c, 1002, &f);
    for t in [2000, 3000] {
        for auto in [&a, &b] {
            assert!(
                almacen
                    .revisar_disparador(auto, &Default::default(), t)
                    .unwrap()
                    .is_none()
            );
        }
    }
    fs::write(dir.join("a.txt"), "externo").unwrap();
    for auto in [&a, &b] {
        assert!(
            almacen
                .revisar_disparador(auto, &Default::default(), 4000)
                .unwrap()
                .is_none()
        );
    }
    for auto in [&a, &b] {
        assert!(
            almacen
                .revisar_disparador(auto, &Default::default(), 5000)
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn contenido_completo_no_se_recorta_y_el_paso_grande_falla() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    struct Largo(String);
    impl Ejecutor for Largo {
        fn correr(&self, _: &Paso, _: &str, _: &AtomicBool) -> Result<String, String> {
            Ok(self.0.clone())
        }
    }
    let a = guardar(
        &almacen,
        &dir,
        vec![
            agente(&dir, "origen"),
            archivo(&dir, "grande.txt", "{{pasos.origen.salida}}"),
        ],
        Disparador::Manual,
    );
    let contenido = "á".repeat(128 * 1024);
    let f = Largo(contenido.clone());
    let c = ejecutar_con(
        &a,
        &f,
        manual(&almacen, &a, 1000),
        &AtomicBool::new(false),
        || 1000,
        |_| {},
    );
    assert_eq!(c.estado, Estado::EsperaAprobacion);
    assert_eq!(c.solicitud.as_ref().unwrap().accion.contenido, contenido);
    almacen.guardar_punto(&a, &c).unwrap();
    almacen.terminar(c.clone()).unwrap();
    let (a, c) = aprobar(&almacen, &c, 1001);
    let c = ejecutar_con(&a, &f, c, &AtomicBool::new(false), || 1002, |_| {});
    almacen.terminar(c.clone()).unwrap();
    assert_eq!(c.estado, Estado::Lista);
    assert_eq!(
        fs::read_to_string(dir.join("grande.txt")).unwrap(),
        contenido
    );
    for (i, (bytes, limite)) in [(256 * 1024 + 1, "256 KB"), (1024 * 1024 + 1, "1 MB")]
        .into_iter()
        .enumerate()
    {
        let momento = 2000 + i as i64;
        let c = ejecutar_con(
            &a,
            &Largo("a".repeat(bytes)),
            manual(&almacen, &a, momento),
            &AtomicBool::new(false),
            || momento,
            |_| {},
        );
        assert_eq!(c.estado, Estado::Error);
        assert!(c.error.as_deref().unwrap().contains(limite));
        assert!(c.solicitud.is_none());
        almacen.terminar(c).unwrap();
    }
}

#[test]
fn reemplazo_aprobado_y_fallo_seguir_no_repite_el_cambio() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let almacen = Almacen::nuevo(&dir);
    let f = Agente(AtomicUsize::new(0));
    fs::write(dir.join("a.txt"), "antes").unwrap();
    let mut p = archivo(&dir, "a.txt", "después");
    p["reemplazar"] = json!(true);
    p["si_falla"] = json!("seguir");
    let a = guardar(
        &almacen,
        &dir,
        vec![p, agente(&dir, "fin")],
        Disparador::Manual,
    );
    let c = correr(&almacen, &a, manual(&almacen, &a, 1000), 1000, &f);
    let (a, c) = aprobar(&almacen, &c, 1001);
    assert_eq!(correr(&almacen, &a, c, 1002, &f).estado, Estado::Lista);
    assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "después");
    let c = correr(&almacen, &a, manual(&almacen, &a, 2000), 2000, &f);
    fs::write(dir.join("a.txt"), "externo").unwrap();
    let (a, c) = aprobar(&almacen, &c, 2001);
    assert_eq!(
        correr(&almacen, &a, c, 2002, &f).estado,
        Estado::ListaConAvisos
    );
    assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "externo");
    assert_eq!(f.0.load(Ordering::SeqCst), 2);
}

#[test]
#[cfg(unix)]
fn reemplazar_la_carpeta_durante_la_espera_no_escribe_en_la_nueva() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let elegida = dir.join("elegida");
    fs::create_dir(&elegida).unwrap();
    let accion = Archivo::preparar(&elegida, "a.txt", "nuevo".into(), false).unwrap();
    fs::rename(&elegida, dir.join("otra")).unwrap();
    fs::create_dir(&elegida).unwrap();
    assert!(accion.ejecutar().is_err());
    assert!(!elegida.join("a.txt").exists());
    assert!(!dir.join("otra/a.txt").exists());
}

#[test]
fn punto_danado_no_bloquea_arranque_vencimiento_lista_ni_aprobacion() {
    static AVISOS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    for operacion in ["arranque", "vencimiento", "lista", "aprobar"] {
        let datos = comun::Datos::nuevos();
        let dir = carpeta(&datos);
        let almacen = Almacen::nuevo(&dir);
        let a = guardar(
            &almacen,
            &dir,
            vec![archivo(&dir, "danado.txt", "mal")],
            Disparador::Manual,
        );
        let b = guardar(
            &almacen,
            &dir,
            vec![archivo(&dir, "sano.txt", "bien")],
            Disparador::Manual,
        );
        let f = Agente(AtomicUsize::new(0));
        let mal = correr(&almacen, &a, manual(&almacen, &a, 1000), 1000, &f);
        let bien = correr(&almacen, &b, manual(&almacen, &b, 1000), 1000, &f);
        let raiz = dir.join("automatizaciones");
        let punto = raiz.join("puntos").join(format!("{}.json", mal.id));
        fs::write(&punto, b"{incompleto").unwrap();
        if operacion == "aprobar" {
            fs::write(raiz.join("corridas/0.json"), "{otro archivo dañado").unwrap();
        }
        drop(almacen);
        let almacen = Almacen::nuevo(&dir).con_registro(|mensaje| {
            AVISOS.lock().unwrap().push(mensaje.to_owned());
        });
        match operacion {
            "arranque" => {
                assert!(almacen.recuperar(1001).unwrap().is_empty());
                assert!(almacen.recuperar_puntos(1001).unwrap().is_empty());
            }
            "vencimiento" => {
                let cerradas = almacen.vencer(1000 + VIGENCIA).unwrap();
                assert!(
                    cerradas
                        .iter()
                        .any(|c| c.id == bien.id && c.estado == Estado::Rechazada)
                );
                assert!(
                    cerradas
                        .iter()
                        .any(|c| c.id == mal.id && c.estado == Estado::Error)
                );
            }
            "lista" => assert_eq!(
                almacen.solicitudes().unwrap(),
                vec![bien.solicitud.clone().unwrap()]
            ),
            "aprobar" => {
                aprobar(&almacen, &bien, 1001);
            }
            _ => unreachable!(),
        }
        let cerrada = almacen.corridas(&a.id).unwrap().remove(0);
        assert!(
            AVISOS
                .lock()
                .unwrap()
                .iter()
                .any(|aviso| { aviso.contains(&mal.id) && aviso.contains("dañado") })
        );
        assert_eq!(cerrada.estado, Estado::Error);
        assert!(cerrada.error.unwrap().contains("dañado"));
        assert!(cerrada.solicitud.is_none());
        assert!(!punto.exists());
        let aislado = fs::read_dir(raiz.join("puntos-danados"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(fs::read(aislado).unwrap(), b"{incompleto");
        let s = mal.solicitud.unwrap();
        assert!(almacen.aprobar(&s.id, &s.huella, 1001).is_err());
        assert!(!dir.join("danado.txt").exists());
        if matches!(operacion, "arranque" | "lista") {
            aprobar(&almacen, &bien, 1001);
        }
        if operacion != "vencimiento" {
            assert_eq!(fs::read_to_string(dir.join("sano.txt")).unwrap(), "bien");
        }
    }
}

#[cfg(unix)]
#[test]
fn permisos_del_archivo_aprobado() {
    use std::os::unix::fs::PermissionsExt;
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    let destino = dir.join("original.txt");
    fs::write(&destino, "antes").unwrap();
    for modo in [0o444, 0o640, 0o7755] {
        fs::set_permissions(&destino, fs::Permissions::from_mode(modo)).unwrap();
        Archivo::preparar(&dir, "original.txt", "después".into(), true)
            .unwrap()
            .ejecutar()
            .unwrap();
        assert_eq!(
            fs::metadata(&destino).unwrap().permissions().mode() & 0o7777,
            modo & 0o777
        );
    }
    let normal = dir.join("normal.txt");
    fs::write(&normal, "normal").unwrap();
    Archivo::preparar(&dir, "nuevo.txt", "nuevo".into(), false)
        .unwrap()
        .ejecutar()
        .unwrap();
    assert_eq!(
        fs::metadata(dir.join("nuevo.txt"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        fs::metadata(normal).unwrap().permissions().mode() & 0o777
    );
}

#[test]
fn nombres_invisibles_se_rechazan_y_contenido_se_conserva() {
    let datos = comun::Datos::nuevos();
    let dir = carpeta(&datos);
    for codigo in (0x200b..=0x200f)
        .chain(0x202a..=0x202e)
        .chain(0x2060..=0x2069)
        .chain([0xfeff])
    {
        let c = char::from_u32(codigo).unwrap();
        assert!(validar_nombre_archivo(&format!("a{c}.txt")).is_err());
        let contenido = format!("a{c}b");
        let accion = Archivo::preparar(&dir, "visible.txt", contenido.clone(), true).unwrap();
        assert_eq!(accion.contenido, contenido);
        accion.ejecutar().unwrap();
        assert_eq!(
            fs::read(dir.join("visible.txt")).unwrap(),
            contenido.as_bytes()
        );
    }
}
