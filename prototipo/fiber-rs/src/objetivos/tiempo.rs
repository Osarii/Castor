use std::time::SystemTime;

/// Devuelve la fecha/hora actual formateada en RFC3339 UTC.
pub fn tiempo_actual_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    formatear_rfc3339(secs)
}

/// Formatea segundos UNIX a cadena RFC3339 UTC.
pub fn formatear_rfc3339(secs: u64) -> String {
    let dias = secs / 86400;
    let resto_dia = secs % 86400;
    let horas = resto_dia / 3600;
    let minutos = (resto_dia % 3600) / 60;
    let segundos = resto_dia % 60;

    let (anio, mes, dia) = dias_a_fecha(dias);
    format!("{anio:04}-{mes:02}-{dia:02}T{horas:02}:{minutos:02}:{segundos:02}Z")
}

/// Parsea una cadena RFC3339 básica a segundos UNIX.
pub fn parsear_tiempo_rfc3339(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let anio: u64 = s[0..4].parse().ok()?;
    let mes: u64 = s[5..7].parse().ok()?;
    let dia: u64 = s[8..10].parse().ok()?;
    let hora: u64 = s[11..13].parse().ok()?;
    let min: u64 = s[14..16].parse().ok()?;
    let sec: u64 = s[17..19].parse().ok()?;

    if !(1..=12).contains(&mes)
        || !(1..=31).contains(&dia)
        || hora > 23
        || min > 59
        || sec > 60
    {
        return None;
    }
    let dias = fecha_a_dias(anio, mes, dia)?;
    Some(dias * 86400 + hora * 3600 + min * 60 + sec)
}

fn dias_a_fecha(mut dias: u64) -> (u64, u64, u64) {
    let mut anio = 1970;
    loop {
        let bisiesto = es_bisiesto(anio);
        let dias_anio = if bisiesto { 366 } else { 365 };
        if dias < dias_anio {
            break;
        }
        dias -= dias_anio;
        anio += 1;
    }
    let dias_mes = if es_bisiesto(anio) {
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
    (anio, mes, dias + 1)
}

fn fecha_a_dias(anio: u64, mes: u64, dia: u64) -> Option<u64> {
    if anio < 1970 {
        return None;
    }
    let mut dias = 0;
    for y in 1970..anio {
        dias += if es_bisiesto(y) { 366 } else { 365 };
    }
    let dias_mes = if es_bisiesto(anio) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    for m in 1..mes {
        dias += dias_mes[(m - 1) as usize];
    }
    dias += dia - 1;
    Some(dias)
}

fn es_bisiesto(anio: u64) -> bool {
    (anio.is_multiple_of(4) && !anio.is_multiple_of(100)) || anio.is_multiple_of(400)
}
