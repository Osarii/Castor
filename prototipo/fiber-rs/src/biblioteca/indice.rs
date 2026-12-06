//! Índice persistente del catálogo de aitmpl. El rowid apunta a la posición en el catálogo validado.
use super::{
    cache,
    consulta::{FiltroCatalogo, LIMITE_MAXIMO, LIMITE_POR_DEFECTO},
    esquema::{CatalogoValidado, RecomendacionSeguridad, TipoElemento},
    resumenes, seguridad,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::{collections::BTreeMap, path::Path, sync::OnceLock};

const INDICE: &str = "catalogo-fts.sqlite";
const VERSION: &str = "1";

pub(super) struct Resultados {
    pub total: usize,
    pub pagina: usize,
    pub total_paginas: usize,
    pub limite: usize,
    pub bloqueadas: usize,
    pub categorias: Vec<String>,
    pub conteos_grupo: BTreeMap<String, usize>,
    pub filas: Vec<usize>,
}

fn termino_fts(texto: &str) -> String {
    texto
        .split(|c: char| !c.is_alphanumeric() && !('\u{0300}'..='\u{036f}').contains(&c))
        .filter(|p| p.chars().any(char::is_alphanumeric))
        .take(12)
        .map(|palabra| format!("\"{palabra}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

pub(super) fn buscar(
    data: Option<&Path>,
    huella: &str,
    catalogo: &CatalogoValidado,
    filtro: &FiltroCatalogo,
) -> Result<Resultados, String> {
    let mut db = match data {
        Some(carpeta) => {
            let ruta = carpeta.join(INDICE);
            cache::validar_no_enlace(carpeta)?;
            std::fs::create_dir_all(carpeta)
                .map_err(|e| format!("BIBLIOTECA_INDICE: no se pudo crear la carpeta: {e}"))?;
            for nombre in [
                INDICE,
                "catalogo-fts.sqlite-journal",
                "catalogo-fts.sqlite-wal",
                "catalogo-fts.sqlite-shm",
            ] {
                cache::validar_no_enlace(&carpeta.join(nombre))?;
            }
            Connection::open(ruta)
        }
        None => Connection::open_in_memory(),
    }
    .map_err(error_indice)?;
    consultar(&mut db, huella, catalogo, filtro).map_err(error_indice)
}

fn error_indice(error: rusqlite::Error) -> String {
    format!("BIBLIOTECA_INDICE: {error}")
}

fn consultar(
    db: &mut Connection,
    huella: &str,
    catalogo: &CatalogoValidado,
    filtro: &FiltroCatalogo,
) -> rusqlite::Result<Resultados> {
    static HUELLA_RESUMENES: OnceLock<String> = OnceLock::new();
    let res = HUELLA_RESUMENES.get_or_init(|| cache::sha256_hex(include_bytes!("resumenes.json")));
    let clave = format!("{VERSION}:{res}:{huella}");
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS indice_huella (clave TEXT NOT NULL)")?;
    let guardada: Option<String> = tx
        .query_row("SELECT clave FROM indice_huella", [], |r| r.get(0))
        .optional()?;
    if guardada.as_deref() != Some(&clave) {
        tx.execute_batch(
            "DROP TABLE IF EXISTS elementos_fts;
             CREATE VIRTUAL TABLE elementos_fts USING fts5(
                nombre, resumen, descripcion, autor, etiquetas, tipo, grupo, ruta, categoria,
                id UNINDEXED, descargas UNINDEXED, seguridad UNINDEXED, bloqueada UNINDEXED,
                tokenize='unicode61 remove_diacritics 2'
             );
             DELETE FROM indice_huella;",
        )?;
        let mut insertar = tx.prepare(
            "INSERT INTO elementos_fts VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
        )?;
        for el in &catalogo.elementos {
            let (resumen, grupo) = resumenes::para_elemento(&el.id, &el.category, &el.description);
            let bloqueada = seguridad::bloqueado(el);
            let estado = match el.skillspector.as_ref().map(|rev| rev.recommendation) {
                None => "sin_revision",
                Some(RecomendacionSeguridad::Safe) => "SAFE",
                Some(RecomendacionSeguridad::DoNotInstall) if bloqueada => "DO_NOT_INSTALL",
                _ => "CAUTION",
            };
            insertar.execute(params![
                el.name,
                resumen,
                el.description,
                el.author,
                el.keywords.join(" "),
                el.tipo.clave(),
                grupo,
                el.path,
                el.category,
                el.id,
                el.downloads.to_be_bytes().as_slice(),
                estado,
                bloqueada,
            ])?;
        }
        tx.execute("INSERT INTO indice_huella VALUES (?1)", [&clave])?;
    }

    let tipo = filtro
        .tipo
        .as_deref()
        .and_then(TipoElemento::desde_clave)
        .map(TipoElemento::clave);
    let categoria = filtro
        .categoria
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && *c != "todas");
    let grupo = filtro
        .grupo
        .as_deref()
        .map(str::trim)
        .filter(|g| !g.is_empty() && *g != "todas");
    let seguridad = filtro
        .seguridad
        .as_deref()
        .filter(|s| matches!(*s, "SAFE" | "CAUTION" | "DO_NOT_INSTALL" | "sin_revision"));
    let termino = termino_fts(filtro.texto.as_deref().unwrap_or_default());
    let (texto, relevancia) = if termino.is_empty() {
        ("?3 = ''", "0.0")
    } else {
        ("elementos_fts MATCH ?3", "bm25(elementos_fts, 8.0, 3.0)")
    };
    let base = format!("FROM elementos_fts
        WHERE (?1 IS NULL OR tipo = ?1) AND (?2 IS NULL OR categoria = ?2 COLLATE NOCASE) AND {texto}");
    let datos = params![
        tipo,
        categoria,
        termino,
        grupo,
        seguridad,
        filtro.mostrar_bloqueadas
    ];
    let (conteos_grupo, bloqueadas) = {
        let sql = format!(
            "SELECT grupo, sum(CASE WHEN (?5 IS NULL OR seguridad = ?5) AND (?6 OR bloqueada = 0) THEN 1 ELSE 0 END),
             sum(CASE WHEN ( ?4 IS NULL OR grupo = ?4 ) AND bloqueada = 1 THEN 1 ELSE 0 END)
             {base} GROUP BY grupo"
        );
        let mut stmt = tx.prepare(&sql)?;
        let mut conteos = BTreeMap::new();
        let mut bloqueadas = 0;
        for fila in stmt.query_map(datos, |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u32>(1)? as usize,
                r.get::<_, u32>(2)? as usize,
            ))
        })? {
            let (grupo, visibles, ocultables) = fila?;
            if visibles > 0 {
                conteos.insert(grupo, visibles);
            }
            bloqueadas += ocultables;
        }
        (conteos, bloqueadas)
    };
    let total = grupo.map_or_else(
        || conteos_grupo.values().sum(),
        |g| *conteos_grupo.get(g).unwrap_or(&0),
    );
    let limite = filtro
        .limite
        .unwrap_or(LIMITE_POR_DEFECTO)
        .clamp(1, LIMITE_MAXIMO);
    let total_paginas = total.div_ceil(limite).max(1);
    let pagina = filtro.pagina.unwrap_or(1).clamp(1, total_paginas);
    let filas = {
        let sql = format!("SELECT rowid {base}
            AND (?4 IS NULL OR grupo = ?4) AND (?5 IS NULL OR seguridad = ?5) AND (?6 OR bloqueada = 0)
            ORDER BY {relevancia}, descargas DESC, nombre COLLATE NOCASE, id LIMIT ?7 OFFSET ?8");
        let mut stmt = tx.prepare(&sql)?;
        let filas = stmt
            .query_map(
                params![
                    tipo,
                    categoria,
                    termino,
                    grupo,
                    seguridad,
                    filtro.mostrar_bloqueadas,
                    limite as i64,
                    ((pagina - 1) * limite) as i64
                ],
                |r| r.get::<_, u32>(0),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        filas.into_iter().map(|rowid| rowid as usize).collect()
    };
    let categorias = {
        let mut stmt = tx.prepare(
            "SELECT DISTINCT categoria FROM elementos_fts
            WHERE (?1 IS NULL OR tipo = ?1) AND categoria <> '' ORDER BY categoria",
        )?;
        let categorias = stmt
            .query_map([tipo], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        categorias
    };
    tx.commit()?;
    Ok(Resultados {
        total,
        pagina,
        total_paginas,
        limite,
        bloqueadas,
        categorias,
        conteos_grupo,
        filas,
    })
}
