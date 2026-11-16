#!/usr/bin/env python3
"""Uso: verificar_citas.py transcripcion.txt salida.json
Acepta la salida de `claude -p --output-format json` (campo "result") o el JSON del extractor directo.
Normaliza (minúsculas, sin tildes, sin puntuación) y comprueba que cada cita exista contigua en la transcripción."""
import json, re, sys, unicodedata

def norm(s):
    s = unicodedata.normalize("NFD", s.lower())
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return re.sub(r"\s+", " ", re.sub(r"[^\w\s]", " ", s)).strip()

trans = norm(open(sys.argv[1], encoding="utf-8").read())
raw = json.load(open(sys.argv[2], encoding="utf-8"))
if isinstance(raw, dict) and "result" in raw:
    txt = raw["result"].strip()
    txt = re.sub(r"^```(?:json)?\s*|\s*```$", "", txt)
    raw = json.loads(txt)
items = raw["items"]
bad, nw = [], []
for i, it in enumerate(items):
    c = norm(it.get("cita", ""))
    n = len(c.split())
    if not c or c not in trans:
        bad.append((i, it.get("tipo"), it.get("cita")))
    if not 6 <= n <= 30:
        nw.append((i, n))
    c2 = norm(it.get("cita2", "") or "")
    if it.get("tipo") == "contradiccion":
        if not c2 or c2 not in trans:
            bad.append((i, "cita2 no verificada", it.get("cita2")))
        elif c2 == c:
            bad.append((i, "cita2 igual a cita", it.get("cita2")))
        if c2 and not 6 <= len(c2.split()) <= 30:
            nw.append((i, len(c2.split())))
    elif c2:
        bad.append((i, "cita2 en tipo no contradiccion", it.get("cita2")))
    if it.get("confirmado") is not False:
        bad.append((i, "confirmado!=false", it.get("texto")))
tipos = {}
for it in items: tipos[it["tipo"]] = tipos.get(it["tipo"], 0) + 1
print(f"ítems: {len(items)}  tipos: {tipos}")
print(f"contradicciones: {tipos.get('contradiccion', 0)}")
print(f"citas verificadas: {len(items)-len(bad)}/{len(items)}")
print(f"citas fuera de 6-30 palabras: {len(nw)}")
for b in bad: print("  FALLA", b)
sys.exit(1 if bad else 0)
