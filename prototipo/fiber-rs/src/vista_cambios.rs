use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TipoLineaDiff { Igual, Agregada, Quitada }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineaDiff { pub tipo: TipoLineaDiff, pub contenido: String, pub num_antes: Option<usize>, pub num_despues: Option<usize> }

pub fn diff_lineas(antes: &str, despues: &str) -> Vec<LineaDiff> {
    let a: Vec<_> = antes.lines().collect();
    let d: Vec<_> = despues.lines().collect();
    let prefijo = a.iter().zip(d.iter()).take_while(|(x, y)| x == y).count();
    let max_sufijo = (a.len() - prefijo).min(d.len() - prefijo);
    let sufijo = a[prefijo..].iter().rev().zip(d[prefijo..].iter().rev()).take(max_sufijo).take_while(|(x, y)| x == y).count();
    let am = &a[prefijo..a.len() - sufijo];
    let dm = &d[prefijo..d.len() - sufijo];

    let mut resultado = Vec::with_capacity(a.len() + d.len() - prefijo - sufijo);
    for (k, &linea) in a[..prefijo].iter().enumerate() {
        resultado.push(LineaDiff { tipo: TipoLineaDiff::Igual, contenido: linea.into(), num_antes: Some(k + 1), num_despues: Some(k + 1) });
    }

    if !am.is_empty() || !dm.is_empty() {
        let cols = dm.len() + 1;
        let mut lcs = vec![0u32; (am.len() + 1) * cols];
        for i in (0..am.len()).rev() {
            for j in (0..dm.len()).rev() {
                lcs[i * cols + j] = if am[i] == dm[j] {
                    lcs[(i + 1) * cols + j + 1] + 1
                } else {
                    lcs[(i + 1) * cols + j].max(lcs[i * cols + j + 1])
                };
            }
        }
        let (mut i, mut j, mut na, mut nd) = (0, 0, prefijo + 1, prefijo + 1);
        while i < am.len() || j < dm.len() {
            if i < am.len() && j < dm.len() && am[i] == dm[j] {
                resultado.push(LineaDiff { tipo: TipoLineaDiff::Igual, contenido: am[i].into(), num_antes: Some(na), num_despues: Some(nd) });
                (i, j, na, nd) = (i + 1, j + 1, na + 1, nd + 1);
            } else if i < am.len() && (j == dm.len() || lcs[(i + 1) * cols + j] >= lcs[i * cols + j + 1]) {
                resultado.push(LineaDiff { tipo: TipoLineaDiff::Quitada, contenido: am[i].into(), num_antes: Some(na), num_despues: None });
                (i, na) = (i + 1, na + 1);
            } else {
                resultado.push(LineaDiff { tipo: TipoLineaDiff::Agregada, contenido: dm[j].into(), num_antes: None, num_despues: Some(nd) });
                (j, nd) = (j + 1, nd + 1);
            }
        }
    }

    let inicio_a = a.len() - sufijo;
    let inicio_d = d.len() - sufijo;
    for k in 0..sufijo {
        resultado.push(LineaDiff { tipo: TipoLineaDiff::Igual, contenido: a[inicio_a + k].into(), num_antes: Some(inicio_a + k + 1), num_despues: Some(inicio_d + k + 1) });
    }
    resultado
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasoActividad { pub tipo: String, pub ruta: Option<String>, pub fallo: bool }

pub fn resumen_actividad(pasos: &[PasoActividad]) -> String {
    let (mut comandos, mut lecturas, mut busquedas, mut web, mut fallos) = (0, 0, 0, 0, 0);
    let mut rutas_editadas = HashSet::new();
    for paso in pasos {
        match paso.tipo.as_str() {
            "exec" => comandos += 1,
            "read" => lecturas += 1,
            "write" | "edit" | "patch" => { if let Some(ruta) = &paso.ruta { rutas_editadas.insert(ruta); } }
            "search" | "fetch" => busquedas += 1,
            "web" => web += 1,
            _ => {}
        }
        fallos += usize::from(paso.fallo);
    }
    let mut partes = Vec::new();
    agregar(&mut partes, comandos, "comando", "comandos");
    agregar(&mut partes, rutas_editadas.len(), "archivo editado", "archivos editados");
    agregar(&mut partes, lecturas, "archivo leído", "archivos leídos");
    agregar(&mut partes, busquedas, "búsqueda", "búsquedas");
    agregar(&mut partes, web, "consulta web", "consultas web");
    agregar(&mut partes, fallos, "falló", "fallaron");
    if partes.is_empty() { "sin actividad".into() } else { partes.join(" · ") }
}

fn agregar(partes: &mut Vec<String>, cantidad: usize, singular: &str, plural: &str) {
    if cantidad > 0 { partes.push(format!("{cantidad} {}", if cantidad == 1 { singular } else { plural })); }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChurnCuadros { pub verdes: usize, pub rojos: usize }

pub fn churn_cuadros(agregadas: usize, borradas: usize) -> ChurnCuadros {
    let total = agregadas.saturating_add(borradas);
    if total == 0 { return ChurnCuadros { verdes: 0, rojos: 0 }; }
    let verdes = ((agregadas.saturating_mul(5) + total / 2) / total).min(5);
    ChurnCuadros { verdes, rojos: 5 - verdes }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diff_lcs_conserva_lineas_y_numeracion() {
        let diff = diff_lineas("uno\ndos\ntres", "uno\nnuevo\ntres");
        assert_eq!(diff.iter().map(|l| &l.tipo).collect::<Vec<_>>(), vec![&TipoLineaDiff::Igual, &TipoLineaDiff::Quitada, &TipoLineaDiff::Agregada, &TipoLineaDiff::Igual]);
        assert_eq!((diff[2].num_antes, diff[2].num_despues), (None, Some(2)));
        assert_eq!(diff_lineas("igual", "igual").len(), 1);
    }
    #[test]
    fn resumen_usa_plurales_orden_y_rutas_unicas() {
        let paso = |tipo: &str, ruta: Option<&str>, fallo| PasoActividad { tipo: tipo.into(), ruta: ruta.map(str::to_owned), fallo };
        let pasos = [paso("edit", Some("a.rs"), false), paso("write", Some("a.rs"), false), paso("patch", Some("b.rs"), false), paso("exec", None, false), paso("exec", None, true), paso("read", None, false)];
        assert_eq!(resumen_actividad(&pasos), "2 comandos · 2 archivos editados · 1 archivo leído · 1 falló");
        assert_eq!(resumen_actividad(&[]), "sin actividad");
    }
    #[test]
    fn churn_distribuye_cinco_cuadros_y_renombre_vacio() {
        assert_eq!(churn_cuadros(0, 0), ChurnCuadros { verdes: 0, rojos: 0 });
        assert_eq!(churn_cuadros(3, 2), ChurnCuadros { verdes: 3, rojos: 2 });
        assert_eq!(churn_cuadros(10, 0), ChurnCuadros { verdes: 5, rojos: 0 });
    }
}
