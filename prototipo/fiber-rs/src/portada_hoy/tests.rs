use super::*;
use crate::objetivos::EstadoTarea::{EnCurso, Fallida, Pendiente, Verificada};
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use crate::resumen_movil::tests::{dir, objetivo};
use crate::resumen_movil::AccionMovil;

fn pedir(o: &Objetivo, antiguo: bool) -> CandidatoHoy { CandidatoHoy { objetivo: o.id.clone(), antiguo } }

fn ver(data: &Path, candidatos: &[CandidatoHoy]) -> PortadaHoy { portada(data, candidatos, &|_| false).unwrap() }

#[test]
fn lo_que_te_necesita_va_antes_que_lo_que_trabaja() {
    let d = dir();
    let trabaja = objetivo(&d, &[Verificada, EnCurso, Pendiente]);
    let detenido = objetivo(&d, &[Verificada, Fallida]);
    let p = ver(&d, &[pedir(&trabaja, false), pedir(&detenido, false)]);
    assert_eq!(p.estado, EstadoPortada::TeNecesita);
    let foco = p.foco.unwrap();
    assert_eq!(foco.proyecto.id, detenido.id);
    assert_eq!(foco.proyecto.fase_actual, Some(1));
    assert!(foco.proyecto.aviso.is_some());
    let accion = &foco.proyecto.acciones[0];
    assert_eq!((accion.accion, accion.fase.as_deref(), accion.usa_cuota), (AccionMovil::Continuar, Some("fase-2"), true));
    assert_eq!(p.proyectos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), [trabaja.id.as_str(), detenido.id.as_str()]);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn un_pendiente_antiguo_no_ocupa_la_portada() {
    let d = dir();
    let viejo = objetivo(&d, &[Fallida]);
    let solo = ver(&d, &[pedir(&viejo, true)]);
    assert_eq!(solo.estado, EstadoPortada::Reposo);
    assert!(solo.foco.is_none());
    assert!(solo.reposo.contains("detenido hace días"), "{}", solo.reposo);
    let trabaja = objetivo(&d, &[EnCurso]);
    let p = ver(&d, &[pedir(&viejo, true), pedir(&trabaja, false)]);
    assert_eq!(p.estado, EstadoPortada::Trabajando);
    let foco = p.foco.unwrap();
    assert_eq!(foco.proyecto.id, trabaja.id);
    assert_eq!(foco.proyecto.agente.as_deref(), Some("Codex"));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn en_reposo_cuenta_los_listos_y_nombra_las_pausas() {
    let d = dir();
    let listo = objetivo(&d, &[Verificada, Verificada]);
    let p = ver(&d, &[pedir(&listo, false)]);
    assert_eq!((p.estado, p.listos), (EstadoPortada::Reposo, 1));
    let pausado = objetivo(&d, &[Verificada, Pendiente]);
    let cancelado = objetivo(&d, &[Fallida]);
    let mut store = StorePorOperacion::nuevo(d.clone());
    store.cambiar(&pausado.id, "pausar", &mut |o| { o.pausado = true; Ok(()) }).unwrap();
    store.cambiar(&cancelado.id, "cancelar", &mut |o| { o.cancelado = true; Ok(()) }).unwrap();
    let p = ver(&d, &[pedir(&listo, false), pedir(&pausado, false), pedir(&cancelado, false)]);
    assert_eq!(p.estado, EstadoPortada::Reposo);
    assert_eq!(p.proyectos.len(), 2);
    assert!(p.reposo.contains("un proyecto en pausa"), "{}", p.reposo);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn un_cierre_fallido_te_necesita_y_un_plazo_vencido_no() {
    let d = dir();
    let o = objetivo(&d, &[Verificada]);
    let carpeta = d.join("objetivos-resultados");
    std::fs::create_dir_all(&carpeta).unwrap();
    let mut cierre = crate::cierre_proyecto::CierreProyecto::default();
    cierre.estado = EstadoCierre::Fallido;
    cierre.error = Some("ARRANQUE_FALLIDO: sin respuesta".into());
    std::fs::write(carpeta.join(format!("{}-cierre.json", o.id)), serde_json::to_string(&cierre).unwrap()).unwrap();
    let p = ver(&d, &[pedir(&o, false)]);
    assert_eq!((p.estado, p.listos), (EstadoPortada::TeNecesita, 0));
    let foco = p.foco.unwrap().proyecto;
    let aviso = foco.aviso.unwrap();
    assert_eq!((aviso.titulo.as_str(), aviso.fase.as_str()), ("El cierre no terminó", "fase-1"));
    assert!(foco.acciones.is_empty());
    let vencido = objetivo(&d, &[Pendiente]);
    StorePorOperacion::nuevo(d.clone()).cambiar(&vencido.id, "vencer", &mut |o| { o.vencido = true; Ok(()) }).unwrap();
    let p = ver(&d, &[pedir(&vencido, false)]);
    assert_eq!(p.estado, EstadoPortada::Reposo);
    assert_eq!(p.proyectos[0].ahora.as_deref(), Some("El plazo del plan venció"));
    std::fs::remove_dir_all(d).unwrap();
}
