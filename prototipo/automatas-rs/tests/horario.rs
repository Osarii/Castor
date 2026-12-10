use automatas_rs::{Disparador, siguiente_en};
use chrono::{FixedOffset, LocalResult, NaiveDate, NaiveDateTime, TimeZone};

fn semana(dias: Vec<i64>, hora: &str) -> Disparador {
    Disparador::Semanal {
        dias,
        hora: hora.into(),
    }
}

#[test]
fn cambia_de_semana_mes_y_ano_y_omite_la_hora_que_ya_paso() {
    let zona = FixedOffset::west_opt(6 * 3600).unwrap();
    let casos = [
        (semana(vec![1], "08:00"), (2026, 1, 4, 15), (2026, 1, 5, 8)),
        (semana(vec![7], "08:00"), (2026, 1, 31, 15), (2026, 2, 1, 8)),
        (
            semana(vec![4], "08:00"),
            (2025, 12, 31, 15),
            (2026, 1, 1, 8),
        ),
        (
            Disparador::Diario {
                hora: "08:00".into(),
            },
            (2026, 1, 5, 9),
            (2026, 1, 6, 8),
        ),
        (
            Disparador::Diario {
                hora: "08:00".into(),
            },
            (2026, 1, 5, 8),
            (2026, 1, 6, 8),
        ),
    ];
    for (disparador, (a, m, d, h), (otro_a, otro_m, otro_d, otra_h)) in casos {
        let despues_de = zona.with_ymd_and_hms(a, m, d, h, 0, 0).unwrap();
        let esperado = zona
            .with_ymd_and_hms(otro_a, otro_m, otro_d, otra_h, 0, 0)
            .unwrap();
        assert_eq!(siguiente_en(&disparador, despues_de), Some(esperado));
    }
    let instante = zona.with_ymd_and_hms(2026, 1, 5, 9, 0, 0).unwrap();
    assert_eq!(siguiente_en(&Disparador::Manual, instante), None);
}

#[derive(Clone)]
struct ZonaConCambio;

impl ZonaConCambio {
    fn transiciones() -> (NaiveDateTime, NaiveDateTime) {
        let instante = |mes, dia, hora| {
            NaiveDate::from_ymd_opt(2026, mes, dia)
                .unwrap()
                .and_hms_opt(hora, 0, 0)
                .unwrap()
        };
        (instante(3, 8, 7), instante(11, 1, 6))
    }
}

impl TimeZone for ZonaConCambio {
    type Offset = FixedOffset;

    fn from_offset(_: &Self::Offset) -> Self {
        Self
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
        let (primavera, otono) = Self::transiciones();
        FixedOffset::west_opt(
            if (primavera..otono).contains(utc) {
                4
            } else {
                5
            } * 3600,
        )
        .unwrap()
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> LocalResult<Self::Offset> {
        let mut compatibles = [4, 5]
            .into_iter()
            .map(|horas| FixedOffset::west_opt(horas * 3600).unwrap())
            .filter(|offset| self.offset_from_utc_datetime(&(*local - *offset)) == *offset);
        match (compatibles.next(), compatibles.next()) {
            (Some(primera), Some(segunda)) => LocalResult::Ambiguous(primera, segunda),
            (Some(unica), None) => LocalResult::Single(unica),
            _ => LocalResult::None,
        }
    }

    fn offset_from_local_date(&self, local: &NaiveDate) -> LocalResult<Self::Offset> {
        self.offset_from_local_datetime(&local.and_hms_opt(0, 0, 0).unwrap())
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> Self::Offset {
        self.offset_from_utc_datetime(&utc.and_hms_opt(0, 0, 0).unwrap())
    }
}

#[test]
fn salta_la_hora_inexistente_y_usa_la_hora_repetida_una_vez() {
    let zona = ZonaConCambio;
    let domingo = semana(vec![7], "02:30");
    let antes = zona.with_ymd_and_hms(2026, 3, 7, 12, 0, 0).unwrap();
    let siguiente = siguiente_en(&domingo, antes).unwrap();
    assert_eq!(
        siguiente,
        zona.with_ymd_and_hms(2026, 3, 15, 2, 30, 0).unwrap()
    );
    let diario = Disparador::Diario {
        hora: "01:30".into(),
    };
    let antes = zona.with_ymd_and_hms(2026, 10, 31, 12, 0, 0).unwrap();
    let primera = zona
        .with_ymd_and_hms(2026, 11, 1, 1, 30, 0)
        .earliest()
        .unwrap();
    assert_eq!(siguiente_en(&diario, antes).unwrap(), primera);
    assert_eq!(
        siguiente_en(&diario, primera).unwrap(),
        zona.with_ymd_and_hms(2026, 11, 2, 1, 30, 0).unwrap()
    );
}
