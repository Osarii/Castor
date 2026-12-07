use super::*;
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
struct Memoria {
    entradas: RefCell<HashMap<String, String>>,
    llamadas: RefCell<Vec<(&'static str, String)>>,
    falla_escritura: bool,
    falla_borrado: bool,
}

impl Almacen for Memoria {
    fn leer(&self, servicio: &str) -> Lectura {
        self.llamadas.borrow_mut().push(("leer", servicio.into()));
        Ok(self.entradas.borrow().get(servicio).cloned())
    }

    fn guardar(&self, servicio: &str, token: &str) -> Result<(), String> {
        self.llamadas
            .borrow_mut()
            .push(("guardar", servicio.into()));
        if self.falla_escritura {
            return Err("Escritura fallida".into());
        }
        self.entradas
            .borrow_mut()
            .insert(servicio.into(), token.into());
        Ok(())
    }

    fn borrar(&self, servicio: &str) -> Result<(), String> {
        self.llamadas.borrow_mut().push(("borrar", servicio.into()));
        if self.falla_borrado {
            return Err("Borrado fallido".into());
        }
        self.entradas.borrow_mut().remove(servicio);
        Ok(())
    }
}

#[test]
fn borrado_fallido_conserva_la_copia_nueva_y_no_se_reintenta_al_abrir() {
    let almacen = Memoria {
        falla_borrado: true,
        ..con_token_anterior()
    };
    assert_eq!(
        leer_con(&mut None, &almacen, Ok),
        Ok(Some("original".into()))
    );
    assert_eq!(almacen.entradas.borrow().len(), 2);
    almacen.llamadas.borrow_mut().clear();
    assert_eq!(
        leer_con(&mut None, &almacen, Ok),
        Ok(Some("original".into()))
    );
    assert_eq!(*almacen.llamadas.borrow(), [("leer", SERVICIO.into())]);
}

fn con_token_anterior() -> Memoria {
    let almacen = Memoria::default();
    almacen
        .entradas
        .borrow_mut()
        .insert(ANTERIOR.into(), "original".into());
    almacen
}

#[test]
fn migra_en_orden_y_vuelve_a_leer_solo_el_servicio_nuevo_en_otra_sesion() {
    let almacen = con_token_anterior();
    let mut cache = None;
    for _ in 0..2 {
        assert_eq!(
            leer_con(&mut cache, &almacen, Ok),
            Ok(Some("original".into()))
        );
    }
    assert_eq!(
        leer_con(&mut None, &almacen, Ok),
        Ok(Some("original".into()))
    );
    assert_eq!(
        *almacen.llamadas.borrow(),
        [
            ("leer", SERVICIO.into()),
            ("leer", ANTERIOR.into()),
            ("guardar", SERVICIO.into()),
            ("borrar", ANTERIOR.into()),
            ("leer", SERVICIO.into()),
        ]
    );
    assert!(!almacen.entradas.borrow().contains_key(ANTERIOR));
}

#[test]
fn escritura_fallida_conserva_el_original_y_no_reintenta_en_la_misma_sesion() {
    let almacen = Memoria {
        falla_escritura: true,
        ..con_token_anterior()
    };
    let mut cache = None;
    for _ in 0..2 {
        assert!(leer_con(&mut cache, &almacen, Ok).is_err());
    }
    assert_eq!(
        *almacen.llamadas.borrow(),
        [
            ("leer", SERVICIO.into()),
            ("leer", ANTERIOR.into()),
            ("guardar", SERVICIO.into()),
        ]
    );
    assert_eq!(
        almacen.entradas.borrow().get(ANTERIOR).map(String::as_str),
        Some("original")
    );
    assert!(!almacen.entradas.borrow().contains_key(SERVICIO));
}

#[test]
fn con_ambos_presentes_solo_lee_el_nuevo() {
    let almacen = con_token_anterior();
    almacen
        .entradas
        .borrow_mut()
        .insert(SERVICIO.into(), "actual".into());
    assert_eq!(leer_con(&mut None, &almacen, Ok), Ok(Some("actual".into())));
    assert_eq!(*almacen.llamadas.borrow(), [("leer", SERVICIO.into())]);
    assert_eq!(almacen.entradas.borrow().len(), 2);
}
