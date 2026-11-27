//! Reglas de validación del host para objetivos persistentes en Quimera.
//!
//! Registra y audita las cuatro comprobaciones operativas esenciales del host:
//! - Continuidad (`continuidad`)
//! - Recuperación (`recuperacion`)
//! - Sustitución (`sustitucion`)
//! - Paralelismo (`paralelismo`)
//!
//! Valida rigurosamente la entrada del operador (resultado booleano, notas de 1 a 1000
//! caracteres sin caracteres de control) y asigna la fecha en formato RFC3339 UTC.

use std::collections::HashSet;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Las cuatro comprobaciones operativas obligatorias del operador sobre el host.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Comprobacion {
    Continuidad,
    Recuperacion,
    Sustitucion,
    Paralelismo,
}

impl Comprobacion {
    /// Lista estática con las cuatro comprobaciones obligatorias.
    pub const TODAS: [Comprobacion; 4] = [
        Comprobacion::Continuidad,
        Comprobacion::Recuperacion,
        Comprobacion::Sustitucion,
        Comprobacion::Paralelismo,
    ];

    /// Devuelve la representación textual estándar en formato `snake_case`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Continuidad => "continuidad",
            Self::Recuperacion => "recuperacion",
            Self::Sustitucion => "sustitucion",
            Self::Paralelismo => "paralelismo",
        }
    }

    /// Parsea una cadena de texto en su variante correspondiente.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "continuidad" => Some(Self::Continuidad),
            "recuperacion" => Some(Self::Recuperacion),
            "sustitucion" => Some(Self::Sustitucion),
            "paralelismo" => Some(Self::Paralelismo),
            _ => None,
        }
    }
}

/// Entrada sin procesar de una observación efectuada por el operador.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ObservacionInput {
    pub comprobacion: Comprobacion,
    pub aprobada: bool,
    pub notas: String,
}

impl ObservacionInput {
    /// Crea una nueva entrada de observación del operador.
    pub fn nueva(comprobacion: Comprobacion, aprobada: bool, notas: impl Into<String>) -> Self {
        Self {
            comprobacion,
            aprobada,
            notas: notas.into(),
        }
    }

    /// Valida que la nota cumpla las restricciones de integridad:
    /// - Longitud entre 1 y 1000 caracteres Unicode (no vacía tras recortar espacios externos).
    /// - Sin caracteres de control Unicode/ASCII (`char::is_control`).
    pub fn validar(&self) -> Result<(), String> {
        let recortada = self.notas.trim();
        let cant = recortada.chars().count();
        if !(1..=1000).contains(&cant) {
            return Err("Describa lo observado en una nota de 1 a 1000 caracteres".into());
        }
        if self.notas.chars().any(char::is_control) {
            return Err("La nota de validación no debe contener caracteres de control".into());
        }
        Ok(())
    }

    /// Valida la observación y la registra con la marca de tiempo RFC3339 UTC actual.
    pub fn registrar(self) -> Result<ObservacionHost, String> {
        self.validar()?;
        let fecha = fecha_actual_rfc3339();
        Ok(ObservacionHost {
            entrada: self,
            fecha,
        })
    }

    /// Valida la observación y la registra con una fecha provista explícitamente.
    pub fn registrar_con_fecha(self, fecha: String) -> Result<ObservacionHost, String> {
        self.validar()?;
        if fecha.trim().is_empty() {
            return Err("La fecha de validación es obligatoria".into());
        }
        Ok(ObservacionHost {
            entrada: self,
            fecha,
        })
    }
}

/// Observación validada y sellada con fecha en el host.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObservacionHost {
    #[serde(flatten)]
    pub entrada: ObservacionInput,
    pub fecha: String,
}

/// Administrador y recopilador de observaciones del host para un objetivo o entorno.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistroValidacionHost {
    pub observaciones: Vec<ObservacionHost>,
}

impl RegistroValidacionHost {
    /// Límite máximo de observaciones guardadas para prevenir crecimiento desmedido.
    pub const LIMITE_MAXIMO: usize = 100;

    /// Crea un nuevo registro vacío.
    pub fn nuevo() -> Self {
        Self {
            observaciones: Vec::new(),
        }
    }

    /// Agrega una observación validada al registro respetando el límite máximo.
    pub fn agregar(&mut self, obs: ObservacionHost) -> Result<(), String> {
        if self.observaciones.len() >= Self::LIMITE_MAXIMO {
            return Err("Se alcanzó el límite de 100 observaciones de host".into());
        }
        self.observaciones.push(obs);
        Ok(())
    }

    /// Devuelve el conjunto de comprobaciones que han sido aprobadas en su observación más reciente.
    pub fn comprobaciones_aprobadas(&self) -> HashSet<Comprobacion> {
        let mut aprobadas = HashSet::new();
        for &comp in &Comprobacion::TODAS {
            if let Some(obs) = self
                .observaciones
                .iter()
                .rev()
                .find(|o| o.entrada.comprobacion == comp)
            {
                if obs.entrada.aprobada {
                    aprobadas.insert(comp);
                }
            }
        }
        aprobadas
    }

    /// Verifica si las cuatro comprobaciones obligatorias están aprobadas.
    pub fn todas_aprobadas(&self) -> bool {
        let aprobadas = self.comprobaciones_aprobadas();
        Comprobacion::TODAS.iter().all(|c| aprobadas.contains(c))
    }

    /// Lista cuáles de las cuatro comprobaciones aún no han sido aprobadas.
    pub fn faltantes(&self) -> Vec<Comprobacion> {
        let aprobadas = self.comprobaciones_aprobadas();
        Comprobacion::TODAS
            .iter()
            .copied()
            .filter(|c| !aprobadas.contains(c))
            .collect()
    }
}

/// Genera la fecha y hora actual formateada en RFC3339 UTC de forma autónoma.
fn fecha_actual_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    formatear_epoch_a_rfc3339(secs)
}

/// Convierte segundos UNIX a formato ISO-8601/RFC3339 básico UTC.
fn formatear_epoch_a_rfc3339(secs: u64) -> String {
    let mut dias = secs / 86400;
    let resto_dia = secs % 86400;
    let horas = resto_dia / 3600;
    let minutos = (resto_dia % 3600) / 60;
    let segundos = resto_dia % 60;

    let mut anio = 1970;
    loop {
        let bisiesto = (anio % 4 == 0 && anio % 100 != 0) || (anio % 400 == 0);
        let dias_anio = if bisiesto { 366 } else { 365 };
        if dias < dias_anio {
            break;
        }
        dias -= dias_anio;
        anio += 1;
    }

    let bisiesto = (anio % 4 == 0 && anio % 100 != 0) || (anio % 400 == 0);
    let dias_mes = if bisiesto {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut mes = 1;
    for &d in &dias_mes {
        if dias < d {
            break;
        }
        dias -= d;
        mes += 1;
    }
    let dia = dias + 1;

    format!("{anio:04}-{mes:02}-{dia:02}T{horas:02}:{minutos:02}:{segundos:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializacion_y_parseo_de_las_cuatro_comprobaciones() {
        for &comp in &Comprobacion::TODAS {
            let nombre = comp.as_str();
            assert_eq!(Comprobacion::parse(nombre), Some(comp));
            let json_str = serde_json::to_string(&comp).unwrap();
            assert_eq!(json_str, format!("\"{nombre}\""));
            let recuperado: Comprobacion = serde_json::from_str(&json_str).unwrap();
            assert_eq!(recuperado, comp);
        }
        assert_eq!(Comprobacion::parse("desconocido"), None);
    }

    #[test]
    fn validacion_de_notas_longitud_y_caracteres_de_control() {
        // Nota válida
        let input_valido = ObservacionInput::nueva(
            Comprobacion::Continuidad,
            true,
            "Reinicio limpio tras corte simulado",
        );
        assert!(input_valido.validar().is_ok());

        // Nota vacía
        let input_vacio = ObservacionInput::nueva(Comprobacion::Continuidad, true, "   ");
        assert!(input_vacio.validar().is_err());

        // Nota que excede 1000 caracteres
        let nota_larga = "a".repeat(1001);
        let input_largo = ObservacionInput::nueva(Comprobacion::Recuperacion, false, nota_larga);
        assert!(input_largo.validar().is_err());

        // Caracteres de control prohibidos (byte nulo, escape, bell)
        let input_control_nulo =
            ObservacionInput::nueva(Comprobacion::Sustitucion, true, "Fallo\0en host");
        assert!(input_control_nulo.validar().is_err());

        let input_control_escape =
            ObservacionInput::nueva(Comprobacion::Paralelismo, true, "Fallo\x1b[31m en host");
        assert!(input_control_escape.validar().is_err());

        let input_control_retorno =
            ObservacionInput::nueva(Comprobacion::Paralelismo, true, "Línea 1\nLínea 2");
        assert!(input_control_retorno.validar().is_err());
    }

    #[test]
    fn registrar_asigna_fecha_rfc3339() {
        let input = ObservacionInput::nueva(
            Comprobacion::Recuperacion,
            true,
            "Host restauró proceso tras reinicio",
        );
        let obs = input.registrar().expect("Debe registrar observación");

        assert_eq!(obs.entrada.comprobacion, Comprobacion::Recuperacion);
        assert!(obs.entrada.aprobada);
        assert!(obs.fecha.contains('T') && obs.fecha.ends_with('Z'));
    }

    #[test]
    fn registro_de_validacion_evalua_las_cuatro_comprobaciones() {
        let mut registro = RegistroValidacionHost::nuevo();
        assert!(!registro.todas_aprobadas());
        assert_eq!(registro.faltantes().len(), 4);

        // Agregamos 3 aprobadas y 1 rechazada
        let obs1 = ObservacionInput::nueva(Comprobacion::Continuidad, true, "OK")
            .registrar()
            .unwrap();
        let obs2 = ObservacionInput::nueva(Comprobacion::Recuperacion, true, "OK")
            .registrar()
            .unwrap();
        let obs3 = ObservacionInput::nueva(Comprobacion::Sustitucion, true, "OK")
            .registrar()
            .unwrap();
        let obs4_fallo = ObservacionInput::nueva(Comprobacion::Paralelismo, false, "Fallo de lock")
            .registrar()
            .unwrap();

        registro.agregar(obs1).unwrap();
        registro.agregar(obs2).unwrap();
        registro.agregar(obs3).unwrap();
        registro.agregar(obs4_fallo).unwrap();

        assert!(!registro.todas_aprobadas());
        assert_eq!(registro.faltantes(), vec![Comprobacion::Paralelismo]);

        // Luego el operador reintenta paralelismo y lo aprueba
        let obs4_exito = ObservacionInput::nueva(Comprobacion::Paralelismo, true, "Lock verificado")
            .registrar()
            .unwrap();
        registro.agregar(obs4_exito).unwrap();

        assert!(registro.todas_aprobadas());
        assert!(registro.faltantes().is_empty());
    }

    #[test]
    fn limite_maximo_de_observaciones() {
        let mut registro = RegistroValidacionHost::nuevo();
        for i in 0..100 {
            let obs = ObservacionInput::nueva(Comprobacion::Continuidad, true, format!("Nota {i}"))
                .registrar()
                .unwrap();
            registro.agregar(obs).unwrap();
        }

        // Intento 101 debe fallar
        let extra = ObservacionInput::nueva(Comprobacion::Continuidad, true, "Excedente")
            .registrar()
            .unwrap();
        assert!(registro.agregar(extra).is_err());
    }
}
