#!/usr/bin/env python3
"""Construye las tres plantillas TAL CUAL (modo repo) a partir de los repos fuente.

Uso: python3 -I construir.py <ai-saas|ecommerce|tailadmin> <repo> <salida_dir>
Escribe en <salida_dir>: <nombre>.zip, valores-originales.json, parche.patch, plantilla.json, lista-archivos.txt
No usa red ni Node. Los archivos del repo se copian byte a byte; solo los de `campos_en` cambian
(cadenas literales sustituidas por {{campo}}).
"""
import difflib, json, os, re, subprocess, sys, zipfile

IGNORADOS = {"package-lock.json", "pnpm-lock.yaml", "yarn.lock", "bun.lockb"}


def archivos_repo(repo):
    out = subprocess.check_output(["git", "-C", repo, "ls-files", "-z"]).split(b"\0")
    res = []
    for r in out:
        if not r:
            continue
        p = r.decode()
        if "node_modules" in p.split("/") or os.path.basename(p) in IGNORADOS:
            continue
        res.append(p)
    return sorted(res)


class Campos:
    def __init__(self):
        self.campos = {}   # nombre -> especificación
        self.valores = {}  # nombre -> texto original

    def nuevo(self, nombre, texto, desc):
        assert re.fullmatch(r"[a-z][a-z0-9_]{0,31}", nombre), nombre
        assert nombre not in self.campos, nombre
        self.campos[nombre] = {"descripcion": f"{desc} (ej.: {texto})"[:300], "max": 80}
        self.valores[nombre] = texto


def ok_literal(t):
    return 1 <= len(t) <= 80 and "\\" not in t and not any(ord(c) < 32 for c in t) and "{{" not in t and "}}" not in t


def trocear(src):
    """[(nombre_seccion, inicio, fin)] por `export const NOMBRE`."""
    marcas = [(m.group(1), m.start()) for m in re.finditer(r"^export const (\w+)", src, re.M)]
    return [(n, s, marcas[i + 1][1] if i + 1 < len(marcas) else len(src)) for i, (n, s) in enumerate(marcas)]


def ai_saas(repo, campos):
    ruta = "constants/index.ts"
    src = open(os.path.join(repo, ruta), encoding="utf-8").read()
    secciones = {
        "navigation": ("nav", "elemento del menú"),
        "starForgeServices": ("serv", "servicio destacado"),
        "roadmap": ("road", "hito de la hoja de ruta"),
        "collabContent": ("collab", "bloque de integraciones"),
        "pricing": ("price", "plan de precios"),
        "benefits": ("ben", "beneficio"),
    }
    pats = [  # (regex, clave)
        (re.compile(r'^(\s*(?:\{ )?(?:id: "\d+", )?)(title|description|price): "([^"\n]*)"', re.M), None),
        (re.compile(r'^(\s+)()()"([^"\n]*)",?$', re.M), "item"),
    ]
    salida = []
    pos = 0
    for nombre, ini, fin in trocear(src):
        if nombre not in secciones:
            continue
        pref, etiqueta = secciones[nombre]
        salida.append(src[pos:ini])
        tramo = src[ini:fin]
        reemplazos = []  # (inicio, fin, texto, clave)
        for m in re.finditer(r'\b(title|description|price|text): "([^"\n]*)"', tramo):
            if m.group(1) == "text":
                continue  # textos largos (>80): se dejan literales
            reemplazos.append((m.start(2) , m.end(2), m.group(2), m.group(1)))
        for m in re.finditer(r'^\s+"([^"\n]*)",?$', tramo, re.M):
            reemplazos.append((m.start(1), m.end(1), m.group(1), "item"))
        reemplazos.sort()
        cont = {}
        nuevo = tramo
        # numeración por clave
        for ini_r, fin_r, texto, clave in reemplazos:
            pass
        partes, cursor = [], 0
        for ini_r, fin_r, texto, clave in reemplazos:
            if not ok_literal(texto):
                continue
            cont[clave] = cont.get(clave, 0) + 1
            abrev = {"title": "tit", "description": "desc", "price": "precio", "item": "txt"}[clave]
            campo = f"{pref}_{abrev}{cont[clave]}"
            campos.nuevo(campo, texto, f"{etiqueta}: {clave}")
            partes.append(tramo[cursor:ini_r])
            partes.append("{{" + campo + "}}")
            cursor = fin_r
        partes.append(tramo[cursor:])
        salida.append("".join(partes))
        pos = fin
    salida.append(src[pos:])
    return {ruta: "".join(salida)}, src, ruta


def snake(s):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", s).lower()


def tailadmin(repo, campos):
    ruta = "src/messages/es.json"
    src = open(os.path.join(repo, ruta), encoding="utf-8").read()
    json.loads(src)
    permitidas = {("common",), ("sidebar", "groups"),("header",), ("userDropdown",), ("notFound",)}
    pila, salida = [], []
    for linea in src.split("\n"):
        m = re.match(r'^(\s*)"([^"]+)":\s*(\{|"([^"\\\n]*)"(,?))\s*$', linea)
        if m:
            nivel = len(m.group(1)) // 2 - 1
            del pila[nivel:]
            if m.group(3) == "{":
                pila.append(m.group(2))
            else:
                texto = m.group(4)
                if ok_literal(texto) and any(tuple(pila[: len(p)]) == p for p in permitidas):
                    pref = {"common": "cm", "sidebar": "sb", "header": "hd", "userDropdown": "ud", "notFound": "nf"}[pila[0]]
                    sub = "g" if pila[:2] == ["sidebar", "groups"] else ("i" if pila[:2] == ["sidebar", "items"] else "")
                    campo = f"{pref}{sub}_{snake(m.group(2))}"[:32]
                    campos.nuevo(campo, texto, f"Texto de la interfaz «{'.'.join(pila + [m.group(2)])}»")
                    linea = f'{m.group(1)}"{m.group(2)}": "{{{{{campo}}}}}"{m.group(5)}'
        salida.append(linea)
    return {ruta: "\n".join(salida)}, src, ruta


def ecommerce(repo, campos):
    cambios = {}
    # merchant.ts: los marcadores de posición que el propio repo pide reemplazar
    r1 = "src/constants/merchant.ts"
    s1 = open(os.path.join(repo, r1), encoding="utf-8").read()
    n = s1
    for clave, pref in [("fitNote", "fit"), ("deliveryEstimate", "entrega"), ("returnPolicy", "devol"), ("shipping", "envio")]:
        m = re.search(rf'{clave}: "([^"\n]*)"', n)
        campos.nuevo(f"merchant_{pref}", m.group(1), f"Texto de la tienda: {clave}")
        n = n[: m.start(1)] + "{{merchant_" + pref + "}}" + n[m.end(1):]
    cambios[r1] = n
    r2 = "src/constants/navigation.ts"
    s2 = open(os.path.join(repo, r2), encoding="utf-8").read()
    n = s2
    for i, m in enumerate(list(re.finditer(r'label: "([^"\n]*)"', s2))):
        campos.nuevo(f"nav_label{i + 1}", m.group(1), "Etiqueta del menú de la tienda")
    cont = [0]
    def sustituye(m):
        cont[0] += 1
        return f'label: "{{{{nav_label{cont[0]}}}}}"'
    n = re.sub(r'label: "([^"\n]*)"', sustituye, s2)
    cambios[r2] = n
    originales = {r1: s1, r2: s2}
    # Archivo NUEVO (el repo no trae semilla): catálogo inicial para el agente, con lista
    campos.campos["productos"] = {
        "tipo": "lista", "max_items": 8,
        "item": {
            "nombre": {"descripcion": "Nombre del producto", "max": 60},
            "descripcion": {"descripcion": "Descripción corta", "max": 80},
            "precio": {"descripcion": "Precio con decimales, ej. 29.90", "max": 10},
            "categoria": {"descripcion": "t-shirts, pants o sweatshirts", "max": 12},
        },
    }
    demo = [
        ("Camiseta básica", "Algodón suave, corte recto", "24.90", "t-shirts"),
        ("Camiseta estampada", "Estampado frontal en tinta al agua", "29.90", "t-shirts"),
        ("Pantalón chino", "Tela ligera y cintura elástica", "49.90", "pants"),
        ("Pantalón cargo", "Bolsillos laterales amplios", "54.90", "pants"),
        ("Sudadera con capucha", "Interior afelpado", "59.90", "sweatshirts"),
        ("Sudadera cuello redondo", "Punto grueso, ajuste cómodo", "52.90", "sweatshirts"),
    ]
    campos.valores["productos"] = [dict(zip(["nombre", "descripcion", "precio", "categoria"], d)) for d in demo]
    nuevo = '{\n  "productos": [\n{{#productos}}    { "nombre": "{{nombre}}", "descripcion": "{{descripcion}}", "precio": "{{precio}}", "categoria": "{{categoria}}" }{{@sep}},\n{{/productos}}\n  ]\n}\n'
    return cambios, originales, "seed/productos.json", nuevo


def main():
    nombre, repo, destino = sys.argv[1:4]
    os.makedirs(destino, exist_ok=True)
    campos = Campos()
    campos_en, originales_por_ruta, nuevos = [], {}, {}
    if nombre == "ai-saas":
        cambios, src, ruta = ai_saas(repo, campos)
        originales_por_ruta = {ruta: src}
    elif nombre == "tailadmin":
        cambios, src, ruta = tailadmin(repo, campos)
        originales_por_ruta = {ruta: src}
    elif nombre == "ecommerce":
        cambios, originales_por_ruta, ruta_nueva, texto_nuevo = ecommerce(repo, campos)
        nuevos[ruta_nueva] = texto_nuevo
    else:
        sys.exit("plantilla desconocida")
    # Llaves literales en archivos con campos -> marcadores reservados {{@abre}} / {{@cierra}}
    marca = re.compile(r"\{\{[a-z0-9_#/]+\}\}")
    def escapa(t):
        partes, cur = [], 0
        for m in marca.finditer(t):
            partes.append(t[cur:m.start()].replace("{{", "{{@abre}}").replace("}}", "{{@cierra}}"))
            partes.append(m.group(0))
            cur = m.end()
        partes.append(t[cur:].replace("{{", "{{@abre}}").replace("}}", "{{@cierra}}"))
        return "".join(partes)
    cambios = {p: escapa(t) for p, t in cambios.items()}
    campos_en = sorted(list(cambios) + list(nuevos))
    URLS = {"ai-saas": ("ai-saas-landing", "https://github.com/AayushBharti/ai-saas-landing-starter"),
            "ecommerce": ("tienda-ecommerce", "https://github.com/MarcosCamara01/ecommerce-template"),
            "tailadmin": ("panel-tailadmin", "https://github.com/TailAdmin/free-react-tailwind-admin-dashboard")}
    nombre_plantilla, url = URLS[nombre]
    commit = subprocess.check_output(["git", "-C", repo, "rev-parse", "HEAD"]).decode().strip()
    lic_nombre = [p for p in archivos_repo(repo) if p.startswith("LICENSE")][0]
    lic_texto = open(os.path.join(repo, lic_nombre), encoding="utf-8").read()
    atribucion = (f"# Atribución\n\nPlantilla basada en {url} (commit {commit}), publicada bajo licencia MIT.\n"
                  "El código se distribuye sin modificaciones salvo los textos marcados como campos en `plantilla.json`.\n\n"
                  f"## Licencia original ({lic_nombre})\n\n{lic_texto}")
    manifest = {
        "version": 1,
        "nombre": nombre_plantilla,
        "modo": "repo",
        "campos_en": campos_en,
        "campos": campos.campos,
    }
    if len(sys.argv) > 4:
        manifest["salida"] = sys.argv[4]
    archivos = archivos_repo(repo)
    with zipfile.ZipFile(os.path.join(destino, f"{nombre}.zip"), "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("plantilla.json", json.dumps(manifest, ensure_ascii=False, indent=1))
        z.writestr("LICENSE-ATRIBUCION.md", atribucion.encode())
        for p in archivos:
            if p in cambios:
                z.writestr(p, cambios[p].encode())
            else:
                z.write(os.path.join(repo, p), p)
        for p, t in nuevos.items():
            z.writestr(p, t.encode())
    with open(os.path.join(destino, "plantilla.json"), "w") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=1)
    with open(os.path.join(destino, "valores-originales.json"), "w") as f:
        json.dump(campos.valores, f, ensure_ascii=False, indent=1)
    with open(os.path.join(destino, "lista-archivos.txt"), "w") as f:
        f.write("\n".join(archivos + list(nuevos)) + "\n")
    parche = []
    for p, nuevo in cambios.items():
        viejo = originales_por_ruta[p]
        parche += difflib.unified_diff(viejo.splitlines(True), nuevo.splitlines(True), f"a/{p}", f"b/{p}")
    for p, t in nuevos.items():
        parche += difflib.unified_diff([], t.splitlines(True), "/dev/null", f"b/{p}")
    with open(os.path.join(destino, "parche.patch"), "w") as f:
        f.write("".join(parche))
    print(nombre, "campos:", len(campos.campos), "archivos:", len(archivos) + len(nuevos))


main()
