use crate::{Automatizacion, Disparador, Motivo, modelo::hora_local};
use chrono::{DateTime, Datelike, Days, Local, TimeZone};

pub fn ahora() -> i64 {
    Local::now().timestamp_millis()
}

pub fn siguiente(disparador: &Disparador, despues_de: DateTime<Local>) -> Option<DateTime<Local>> {
    siguiente_en(disparador, despues_de)
}

pub fn siguiente_en<T: TimeZone>(
    disparador: &Disparador,
    despues_de: DateTime<T>,
) -> Option<DateTime<T>> {
    let (hora, dias) = match disparador {
        Disparador::Manual | Disparador::Carpeta { .. } | Disparador::Fase { .. } => return None,
        Disparador::Intervalo { minutos } => {
            return despues_de
                .checked_add_signed(chrono::Duration::minutes(i64::from(*minutos).max(5)));
        }
        Disparador::Diario { hora } => (hora, None),
        Disparador::Semanal { hora, dias } => (hora, Some(dias)),
    };
    let hora = hora_local(hora)?;
    let zona = despues_de.timezone();
    let hoy = despues_de.date_naive();
    for desplazamiento in 0..=14 {
        let fecha = hoy.checked_add_days(Days::new(desplazamiento))?;
        if dias.is_some_and(|dias| !dias.contains(&i64::from(fecha.weekday().number_from_monday())))
        {
            continue;
        }
        // En un salto de reloj se omite la hora inexistente y la hora repetida se usa una vez.
        if let Some(instante) = zona.from_local_datetime(&fecha.and_time(hora)).earliest()
            && instante > despues_de
        {
            return Some(instante);
        }
    }
    None
}

pub(crate) fn proxima_desde(disparador: &Disparador, ahora: i64) -> Option<i64> {
    siguiente(disparador, Local.timestamp_millis_opt(ahora).single()?)
        .map(|instante| instante.timestamp_millis())
}

pub fn vencidas(lista: &[Automatizacion], ahora: i64) -> Vec<(String, Motivo)> {
    let mut entradas: Vec<_> = lista
        .iter()
        .filter(|a| !a.pausada && !matches!(a.disparador, Disparador::Manual))
        .filter_map(|a| a.proxima.filter(|&p| p <= ahora).map(|p| (p, &a.id)))
        .collect();
    entradas.sort_unstable();
    entradas
        .into_iter()
        .map(|(proxima, id)| {
            let motivo = if ahora.saturating_sub(proxima) > 5 * 60 * 1000 {
                Motivo::Atrasada
            } else {
                Motivo::Horario
            };
            (id.clone(), motivo)
        })
        .collect()
}
