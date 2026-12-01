use super::*;

pub fn load_template_zip(zip: &[u8]) -> Result<Template, ContractError> {
    if zip.len() < 22 || zip.len() > TEMPLATE_MAX_BYTES {
        return Err(err("ZIP_SIZE"));
    }
    let eocd = (0..=zip.len() - 22)
        .rev()
        .find(|&i| zip.get(i..i + 4) == Some(b"PK\x05\x06".as_slice()))
        .ok_or_else(|| err("ZIP"))?;
    let entries = u16_at(zip, eocd + 10)?;
    let cd_size = u32_at(zip, eocd + 12)?;
    let cd = u32_at(zip, eocd + 16)?;
    if entries == 0
        || entries > TEMPLATE_MAX_FILES
        || cd.checked_add(cd_size).filter(|&end| end <= eocd).is_none()
    {
        return Err(err("ZIP"));
    }
    let mut pos = cd;
    let mut files = BTreeMap::new();
    let mut total = 0usize;
    for _ in 0..entries {
        if zip.get(pos..pos + 4) != Some(b"PK\x01\x02".as_slice()) {
            return Err(err("ZIP"));
        }
        let flags = u16_at(zip, pos + 8)?;
        let method = u16_at(zip, pos + 10)?;
        let expected_crc = u32_at(zip, pos + 16)? as u32;
        let compressed = u32_at(zip, pos + 20)?;
        let expanded = u32_at(zip, pos + 24)?;
        let name_len = u16_at(zip, pos + 28)?;
        let extra_len = u16_at(zip, pos + 30)?;
        let comment_len = u16_at(zip, pos + 32)?;
        let external = u32_at(zip, pos + 38)?;
        let local = u32_at(zip, pos + 42)?;
        let end = pos
            .checked_add(46 + name_len + extra_len + comment_len)
            .filter(|&v| v <= eocd)
            .ok_or_else(|| err("ZIP"))?;
        if flags & 1 != 0 || flags & 0x40 != 0 || method > 8 || (external >> 16) & 0xf000 == 0xa000
        {
            return Err(err("ZIP_UNSAFE"));
        }
        let name = std::str::from_utf8(&zip[pos + 46..pos + 46 + name_len])
            .map_err(|_| err("ZIP_NAME"))?;
        if expanded > TEMPLATE_MAX_BYTES
            || (method == 8
                && (compressed == 0
                    || expanded > compressed.saturating_mul(TEMPLATE_MAX_COMPRESSION_RATIO)))
        {
            return Err(err("ZIP_UNSAFE"));
        }
        if ignored_name(name) {
            pos = end;
            continue;
        }
        if !safe_name(name)
            || files.contains_key(name)
            || total
                .checked_add(expanded)
                .filter(|&v| v <= TEMPLATE_MAX_BYTES)
                .is_none()
        {
            return Err(err("ZIP_UNSAFE"));
        }
        if zip.get(local..local + 4) != Some(b"PK\x03\x04".as_slice()) {
            return Err(err("ZIP"));
        }
        let local_name = u16_at(zip, local + 26)?;
        let local_extra = u16_at(zip, local + 28)?;
        let start = local
            .checked_add(30 + local_name + local_extra)
            .ok_or_else(|| err("ZIP"))?;
        let data = zip
            .get(start..start.checked_add(compressed).ok_or_else(|| err("ZIP"))?)
            .ok_or_else(|| err("ZIP"))?;
        let raw = if method == 0 {
            if compressed != expanded {
                return Err(err("ZIP"));
            }
            data.to_vec()
        } else if method == 8 {
            inflate_raw(data, expanded)?
        } else {
            return Err(err("ZIP_UNSUPPORTED"));
        };
        if raw.len() != expanded || crc32(&raw) != expected_crc {
            return Err(err("ZIP"));
        }
        total += raw.len();
        files.insert(name.to_string(), raw);
        pos = end;
    }
    let manifest_bytes = files
        .remove("plantilla.json")
        .ok_or_else(|| err("ZIP_REQUIRED"))?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes).map_err(|_| err("MANIFEST"))?;
    let fields = parse_fields(&manifest)?;
    let repo = manifest
        .get("modo")
        .map_or(Ok(false), |v| match v.as_str() {
            Some("repo") => Ok(true),
            Some(_) => Err(err("MANIFEST")),
            None => Err(err("MANIFEST")),
        })?;
    let campos_en: HashSet<String> = if repo {
        manifest
            .get("campos_en")
            .and_then(Value::as_array)
            .ok_or_else(|| err("MANIFEST"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .filter(|p| safe_name(p))
                    .map(str::to_string)
                    .ok_or_else(|| err("MANIFEST"))
            })
            .collect::<Result<_, _>>()?
    } else {
        HashSet::new()
    };
    if !repo && files.keys().any(|name| !legacy_name(name))
        || repo && campos_en.iter().any(|name| !files.contains_key(name))
    {
        return Err(err("MANIFEST"));
    }
    let salida = manifest
        .get("salida")
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(salida) = &salida {
        if !safe_output_dir(salida) {
            return Err(err("MANIFEST"));
        }
    }
    let permite_externos = manifest
        .get("permite_externos")
        .map_or(Ok(HashSet::new()), |v| {
            v.as_array()
                .ok_or_else(|| err("MANIFEST"))
                .and_then(|items| {
                    items
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_string)
                                .ok_or_else(|| err("MANIFEST"))
                        })
                        .collect()
                })
        })?;
    let html = files
        .get("index.html")
        .map(|raw| String::from_utf8(raw.clone()).map_err(|_| err("UTF8")))
        .transpose()?
        .unwrap_or_default();
    if !repo && salida.is_none() && html.is_empty() {
        return Err(err("ZIP_REQUIRED"));
    }
    let mut all_text = String::new();
    for (name, raw) in &files {
        if (!repo && is_text(name)) || (repo && campos_en.contains(name)) {
            let text = std::str::from_utf8(raw).map_err(|_| err("UTF8"))?;
            validate_markers(text, name, &fields)?;
            if !repo {
                validate_output(text, name, &permite_externos)?;
            }
            all_text.push_str(text);
        }
    }
    if fields
        .iter()
        .any(|(field, spec)| spec.item.is_none() && !all_text.contains(&format!("{{{{{field}}}}}")))
    {
        return Err(err("MARKERS"));
    }
    let license = files
        .iter()
        .find(|(name, _)| name.starts_with("LICENSE"))
        .map(|(_, data)| data.clone());
    Ok(Template {
        html,
        fields,
        license,
        files,
        salida,
        permite_externos,
        repo,
        campos_en,
        descripcion: manifest
            .get("descripcion")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(300)
            .collect(),
    })
}
