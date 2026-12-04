#!/usr/bin/env python3
"""Biblioteca 2D: láminas de dibujo (JPG/PNG, línea negra sobre blanco)
convertidas en símbolos de planta para ArchiSim y para cualquier CAD.

    python3 scripts/biblioteca_2d.py hojas  <láminas> <trabajo>
        Separa las piezas de cada lámina y dibuja <trabajo>/hojas/<lámina>.png
        con cada pieza numerada, y <trabajo>/piezas.json (id, lámina, caja).
        Con eso se escribe a mano (o se revisa) el fichero de nombres.

    python3 scripts/biblioteca_2d.py construir <láminas> <nombres.json> <salida>
        Escribe la biblioteca:
          <salida>/Símbolos de planta/<lámina>.dxf  un bloque por pieza, en mm
              y a tamaño real, colocados como en la lámina. Es lo que lee la
              carpeta «Símbolos de planta» de la biblioteca de ArchiSim
              (`archisim_export::symbol::symbols_from_dxf`).
          <salida>/svg/<categoría>/<id>.svg        una pieza por fichero, en mm
          <salida>/catalogo.json                   nombre, medidas, capa…
          <salida>/control/<lámina>.png            cada pieza sobre una trama
              de suelo, para ver que la máscara tapa el pavimento.

Cada pieza lleva:
  - una máscara: su silueta exterior rellena de blanco (capa MASCARA en el
    DXF, <g id="mask"> en el SVG), que tapa la trama del suelo;
  - sus líneas como ejes de trazo (no contornos de mancha), en dos plumillas
    según el grueso del trazo dibujado: CONTORNO (0,18 mm) y DETALLE (0,09 mm).

Fichero de nombres (JSON), por id de pieza:
    "3C-07": {"nombre": "Plato llano con cubiertos", "mm": 270,
              "pared": "arriba", "capa": "objetos"}
  mm     lado mayor real de la pieza (si falta, la escala media de la lámina)
  pared  lado que va contra la pared: arriba, abajo, izquierda, derecha; se
         gira para que quede arriba y el punto de inserción va en su centro.
         Sin él, la pieza es exenta y se inserta por su centro.
  capa   mobiliario | objetos | personas (orden de dibujo 10, 20, 30);
         por defecto la de la lámina.
  fuera  true para dejarla fuera (restos, piezas partidas); sigue entrando
         en los conjuntos de los que forma parte.
Los conjuntos (varias piezas juntas tal y como están en la lámina) toman la
escala de sus piezas, o su propio «mm» si lo tienen.

Requiere: opencv-python, numpy, scikit-image, ezdxf.
"""
import json
import os
import re
import sys
import unicodedata

import cv2
import numpy as np
from skimage.morphology import skeletonize

ESCALA = 2  # se trabaja con la lámina al doble: los trazos de 1 px quedan continuos
UMBRAL = 222  # gris por debajo: tinta (recoge el antialias de los trazos finos)
MOTA = 30  # px² (al doble): manchas sueltas menores son ruido del JPEG
CIERRE_PIEZA = 15  # px: trazos de una misma pieza
CIERRE_CONJUNTO = 90  # px: piezas que forman un conjunto
AREA_MIN = 3000  # px² de caja: lo menor no es una pieza
MARGEN = 8
GRUESO = 5.5  # px al doble: trazos más anchos son contorno
PLUMAS = {"CONTORNO": 0.18, "DETALLE": 0.09}  # mm de papel
CAPAS = {"mobiliario": 10, "objetos": 20, "personas": 30}


def slug(s):
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def codigo_lamina(nombre):
    """«3C (Ampliación 1). Desayuno…» → «3C-A1»; «2B (Corregida)…» → «2B-C»."""
    cabeza = nombre.split(". ")[0]
    m = re.match(r"\s*([0-9]+[A-Z])\s*(?:\((.*)\))?", cabeza)
    if not m:
        return slug(cabeza).upper()
    base, par = m.group(1), m.group(2)
    if not par:
        return base
    letras = "".join(w[0] if not w[0].isdigit() else w for w in par.split() if w.lower() != "y")
    return f"{base}-{unicodedata.normalize('NFKD', letras).encode('ascii', 'ignore').decode().upper()}"


def capa_lamina(nombre):
    n = nombre.lower()
    if any(k in n for k in ("actores", "personas", "circulación", "interacción", "accesibilidad",
                            "mascotas", "músicos", "niños")):
        return "personas"
    if any(k in n for k in ("objetos", "overlays", "vajilla", "desayuno", "sobremesa", "textiles",
                            "electrodomésticos", "preparación", "vida exterior", "picnic",
                            "producto", "juegos", "herramientas", "accesorios", "música, pintura",
                            "equipamiento de barra")):
        return "objetos"
    return "mobiliario"


def laminas(entrada):
    for raiz, _, archivos in sorted(os.walk(entrada)):
        for a in sorted(archivos):
            if a.lower().endswith((".jpg", ".jpeg", ".png")):
                cat = re.sub(r"^\d+\.\s*", "", os.path.basename(raiz))
                yield os.path.join(raiz, a), cat, a


# --------------------------------------------------------------- separar

def tinta_de(ruta):
    img = cv2.imdecode(np.fromfile(ruta, np.uint8), cv2.IMREAD_GRAYSCALE)
    img = cv2.resize(img, None, fx=ESCALA, fy=ESCALA, interpolation=cv2.INTER_CUBIC)
    tinta = np.where(img < UMBRAL, 255, 0).astype(np.uint8)
    n, lab, st, _ = cv2.connectedComponentsWithStats(tinta, 8)
    motas = np.isin(lab, np.where(st[:, 4] < MOTA)[0]) & (lab > 0)
    tinta[motas] = 0
    quitar_rotulos(tinta, lab, st)
    return tinta


def quitar_rotulos(tinta, lab, st):
    """Borra los rótulos «(1)», «(2)»… de las láminas: dos paréntesis (trazos
    finos y altos) a la misma altura con poco entre ellos."""
    par = [i for i in range(1, len(st))
           if 45 <= st[i, 3] <= 120 and st[i, 2] <= st[i, 3] / 2.2 and st[i, 4] < 1200]
    for a in par:
        for b in par:
            xa, ya, wa, ha = st[a, :4]
            xb, yb, wb, hb = st[b, :4]
            if xb > xa and abs(ya - yb) < 12 and abs(ha - hb) < 14 and 15 < xb - (xa + wa) < 80:
                y0, y1 = min(ya, yb) - 2, max(ya + ha, yb + hb) + 2
                tinta[y0:y1, xa - 2:xb + wb + 2] = 0


def rellenar(b):
    """La silueta: lo que no se alcanza desde fuera."""
    h, w = b.shape
    pad = cv2.copyMakeBorder(b, 1, 1, 1, 1, cv2.BORDER_CONSTANT, value=0)
    flood = pad.copy()
    cv2.floodFill(flood, np.zeros((h + 4, w + 4), np.uint8), (0, 0), 255)
    return (pad | cv2.bitwise_not(flood))[1:-1, 1:-1]


def separar(tinta):
    """Piezas (sin las que quedan dentro de otra) y conjuntos de varias."""
    def regiones(radio, macizas):
        k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (radio, radio))
        b = cv2.morphologyEx(tinta, cv2.MORPH_CLOSE, k) if macizas else cv2.dilate(tinta, k)
        if macizas:
            b = rellenar(b)
        n, lab, st, _ = cv2.connectedComponentsWithStats(b, 8)
        return [(lab == i, st[i]) for i in range(1, n) if st[i, 2] * st[i, 3] >= AREA_MIN]

    piezas = sorted(regiones(CIERRE_PIEZA, True), key=lambda p: -p[1][4])
    elegidas = []
    for reg, st in piezas:
        if not any((reg & r).sum() > 0.9 * reg.sum() for r, _ in elegidas):
            elegidas.append((reg, st))
    fila = lambda e: (round(e[1][1] / 600), e[1][0])  # orden de lectura
    elegidas.sort(key=fila)
    conjuntos = []
    for reg, st in sorted(regiones(CIERRE_CONJUNTO, False), key=fila):
        dentro = [i for i, (r, _) in enumerate(elegidas) if (r & reg).any()]
        if len(dentro) > 1:
            conjuntos.append((reg, st, dentro))
    return elegidas, conjuntos


# --------------------------------------------------------------- trazar

VECINOS = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]


def ejes(lin):
    """Los trazos de una pieza como polilíneas por su eje, con su grueso."""
    esq = skeletonize(lin > 0)
    dist = cv2.distanceTransform((lin > 0).astype(np.uint8), cv2.DIST_L2, 5)
    ys, xs = np.nonzero(esq)
    puntos = set(zip(ys.tolist(), xs.tolist()))
    grado = {p: sum((p[0] + dy, p[1] + dx) in puntos for dy, dx in VECINOS) for p in puntos}
    usadas = set()

    def arista(a, b):
        return (a, b) if a < b else (b, a)

    def seguir(inicio, siguiente):
        camino = [inicio, siguiente]
        usadas.add(arista(inicio, siguiente))
        prev, cur = inicio, siguiente
        while grado[cur] == 2:
            nxt = None
            for dy, dx in VECINOS:
                q = (cur[0] + dy, cur[1] + dx)
                if q in puntos and q != prev and arista(cur, q) not in usadas:
                    nxt = q
                    break
            if nxt is None:
                break
            usadas.add(arista(cur, nxt))
            camino.append(nxt)
            prev, cur = cur, nxt
        return camino

    caminos = []
    nudos = [p for p in puntos if grado[p] != 2]
    for p in nudos:
        for dy, dx in VECINOS:
            q = (p[0] + dy, p[1] + dx)
            if q in puntos and arista(p, q) not in usadas:
                caminos.append(seguir(p, q))
    for p in puntos:  # lazos cerrados sin nudos
        for dy, dx in VECINOS:
            q = (p[0] + dy, p[1] + dx)
            if q in puntos and arista(p, q) not in usadas:
                caminos.append(seguir(p, q))
    out = []
    for c in caminos:
        if len(c) < 4:
            continue
        arr = np.array([[x, y] for y, x in c], np.float32)
        cerrado = len(c) > 8 and abs(c[0][0] - c[-1][0]) <= 1 and abs(c[0][1] - c[-1][1]) <= 1
        simp = cv2.approxPolyDP(arr.reshape(-1, 1, 2), 0.9, cerrado).reshape(-1, 2)
        if len(simp) < 2:
            continue
        grueso = 2 * float(np.median([dist[y, x] for y, x in c]))
        out.append((simp, cerrado, grueso))
    return out


def unir_ejes(trazos, tol=2.5):
    """Junta en una polilínea los tramos que se tocan por un extremo y
    siguen en la misma plumilla (menos entidades en el DXF)."""
    trazos = [[t[0].tolist(), t[1], t[2] >= GRUESO] for t in trazos]
    cambiado = True
    while cambiado:
        cambiado = False
        for i in range(len(trazos)):
            a = trazos[i]
            if a is None or a[1]:
                continue
            for j in range(i + 1, len(trazos)):
                b = trazos[j]
                if b is None or b[1] or b[2] != a[2]:
                    continue
                cerca = lambda p, q: abs(p[0] - q[0]) <= tol and abs(p[1] - q[1]) <= tol
                pa, pb = a[0], b[0]
                if cerca(pa[-1], pb[0]):
                    a[0] = pa + pb[1:]
                elif cerca(pa[-1], pb[-1]):
                    a[0] = pa + pb[-2::-1]
                elif cerca(pa[0], pb[-1]):
                    a[0] = pb + pa[1:]
                elif cerca(pa[0], pb[0]):
                    a[0] = pb[::-1] + pa[1:]
                else:
                    continue
                trazos[j] = None
                cambiado = True
    return [t for t in trazos if t is not None]


def mascara(lin):
    """Silueta exterior simplificada: lista de polígonos (px)."""
    k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (13, 13))
    sil = rellenar(cv2.morphologyEx(lin, cv2.MORPH_CLOSE, k))
    cs, _ = cv2.findContours(sil, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)
    polys = []
    for c in cs:
        if cv2.contourArea(c) < 200:
            continue
        p = cv2.approxPolyDP(c, 1.2, True).reshape(-1, 2)
        if len(p) >= 3:
            polys.append(p.astype(float))
    return polys


# --------------------------------------------------------------- hojas

def hoja_numerada(ruta, piezas, conjuntos, codigo, destino):
    img = cv2.imdecode(np.fromfile(ruta, np.uint8), cv2.IMREAD_COLOR)
    f = 1400 / img.shape[1]
    img = cv2.resize(img, None, fx=f, fy=f, interpolation=cv2.INTER_AREA)
    k = f / ESCALA
    for reg, st, dentro in conjuntos:
        x, y, w, h = [int(v * k) for v in st[:4]]
        cv2.rectangle(img, (x - 6, y - 6), (x + w + 6, y + h + 6), (200, 120, 0), 1)
    for i, (reg, st) in enumerate(piezas, 1):
        x, y, w, h = [int(v * k) for v in st[:4]]
        cv2.rectangle(img, (x, y), (x + w, y + h), (0, 0, 220), 1)
        cv2.putText(img, str(i), (x + 2, y + 22), cv2.FONT_HERSHEY_SIMPLEX, 0.8, (0, 0, 220), 2)
    cv2.putText(img, codigo, (10, 30), cv2.FONT_HERSHEY_SIMPLEX, 1, (0, 0, 0), 2)
    cv2.imwrite(destino, img)


def orden_hojas(entrada, trabajo):
    os.makedirs(os.path.join(trabajo, "hojas"), exist_ok=True)
    todo = []
    for ruta, cat, nombre in laminas(entrada):
        cod = codigo_lamina(nombre)
        piezas, conjuntos = separar(tinta_de(ruta))
        hoja_numerada(ruta, piezas, conjuntos, cod, os.path.join(trabajo, "hojas", cod + ".png"))
        for i, (_, st) in enumerate(piezas, 1):
            todo.append({"id": f"{cod}-{i:02d}", "lamina": nombre, "caja": [int(v) // ESCALA for v in st[:4]]})
        for i, (_, st, dentro) in enumerate(conjuntos, 1):
            todo.append({"id": f"{cod}-C{i}", "lamina": nombre, "piezas": [f"{cod}-{d + 1:02d}" for d in dentro],
                         "caja": [int(v) // ESCALA for v in st[:4]]})
        print(f"{cod}: {len(piezas)} piezas, {len(conjuntos)} conjuntos")
    with open(os.path.join(trabajo, "piezas.json"), "w") as f:
        json.dump(todo, f, ensure_ascii=False, indent=1)


# --------------------------------------------------------------- construir

GIRO = {"arriba": 0, "derecha": 1, "abajo": 2, "izquierda": 3}  # cuartos de vuelta (antihorario)


def pieza_en_mm(reg, st, tinta, mm_px, pared):
    """Ejes y máscara de una pieza en mm, con el origen en su punto de
    inserción y el eje y hacia arriba (como en CAD); la pared arriba."""
    x, y, w, h = st[:4]
    x0, y0 = max(x - MARGEN, 0), max(y - MARGEN, 0)
    x1, y1 = min(x + w + MARGEN, tinta.shape[1]), min(y + h + MARGEN, tinta.shape[0])
    lin = tinta[y0:y1, x0:x1] * reg[y0:y1, x0:x1]
    trazos = unir_ejes(ejes(lin))
    masc = mascara(lin)
    cx, cy = x + w / 2 - x0, y + h / 2 - y0
    q = GIRO.get(pared, 0)

    def a_mm(p):
        u, v = (p[0] - cx) * mm_px, (cy - p[1]) * mm_px  # y arriba
        for _ in range(q):  # girar (antihorario) para que la pared quede arriba
            u, v = -v, u
        return [u, v]

    trazos = [([a_mm(p) for p in t[0]], t[1], t[2]) for t in trazos]
    masc = [[a_mm(p) for p in poly] for poly in masc]
    todos = [p for t in trazos for p in t[0]] + [p for m in masc for p in m]
    xs, ys = [p[0] for p in todos], [p[1] for p in todos]
    lo, hi = (min(xs), min(ys)), (max(xs), max(ys))
    if pared in GIRO:  # inserción en el centro del lado de la pared
        dx, dy = -(lo[0] + hi[0]) / 2, -hi[1]
    else:
        dx, dy = -(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2
    mover = lambda p: [round(p[0] + dx, 1), round(p[1] + dy, 1)]
    trazos = [([mover(p) for p in t[0]], t[1], t[2]) for t in trazos]
    masc = [[mover(p) for p in m] for m in masc]
    caja = [lo[0] + dx, lo[1] + dy, hi[0] + dx, hi[1] + dy]
    return trazos, masc, caja


def svg_de(ident, nombre, trazos, masc, caja):
    x0, y0, x1, y1 = caja
    w, h = x1 - x0, y1 - y0
    # SVG con y hacia abajo: se invierte y; el origen (0,0) es el de inserción.
    pts = lambda ps: " ".join(f"{p[0]:.1f},{-p[1]:.1f}" for p in ps)
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" id="{ident}" '
           f'viewBox="{x0:.1f} {-y1:.1f} {w:.1f} {h:.1f}" width="{w:.0f}mm" height="{h:.0f}mm">',
           f"<title>{nombre}</title>",
           '<g id="mask" fill="#FFFFFF" stroke="none">',
           *[f'<polygon points="{pts(m)}"/>' for m in masc],
           "</g>",
           '<g id="lines" fill="none" stroke="currentColor" stroke-linecap="round" '
           'stroke-linejoin="round" vector-effect="non-scaling-stroke">']
    for ps, cerrado, grueso in trazos:
        tag = "polygon" if cerrado else "polyline"
        pen = "contorno" if grueso else "detalle"
        sw = 1.4 if grueso else 0.7
        out.append(f'<{tag} class="{pen}" stroke-width="{sw}" vector-effect="non-scaling-stroke" '
                   f'points="{pts(ps)}"/>')
    out.append("</g></svg>")
    return "\n".join(out)


def bloque_dxf(doc, ident, trazos, masc):
    from ezdxf import colors
    blk = doc.blocks.new(name=ident)
    for m in masc:
        hatch = blk.add_hatch(dxfattribs={"layer": "MASCARA"})
        hatch.rgb = (255, 255, 255)
        hatch.paths.add_polyline_path([tuple(p) for p in m], is_closed=True)
    for ps, cerrado, grueso in trazos:
        capa = "CONTORNO" if grueso else "DETALLE"
        blk.add_lwpolyline([tuple(p) for p in ps], close=cerrado,
                           dxfattribs={"layer": capa, "color": colors.BYLAYER})
    return blk


def nuevo_dxf():
    import ezdxf
    doc = ezdxf.new("R2010", setup=False)
    doc.header["$INSUNITS"] = 4  # mm
    doc.header["$MEASUREMENT"] = 1
    doc.layers.add("MASCARA", color=7, true_color=0xFFFFFF)
    doc.layers.add("CONTORNO", color=7, lineweight=18)
    doc.layers.add("DETALLE", color=8, lineweight=9)
    doc.layers.add("NOMBRES", color=3)
    return doc


def control(trazos_mm, masc_mm, caja, destino, lado=260):
    """La pieza sobre una trama de suelo (comprueba la máscara)."""
    x0, y0, x1, y1 = caja
    s = (lado - 20) / max(x1 - x0, y1 - y0, 1)
    c = np.full((lado, lado, 3), 255, np.uint8)
    for k in range(-lado, lado, 10):
        cv2.line(c, (k, 0), (k + lado, lado), (190, 160, 120), 1)
    ox, oy = (lado - (x1 - x0) * s) / 2, (lado - (y1 - y0) * s) / 2
    px = lambda p: (int(ox + (p[0] - x0) * s), int(oy + (y1 - p[1]) * s))
    for m in masc_mm:
        cv2.fillPoly(c, [np.array([px(p) for p in m], np.int32)], (255, 255, 255))
    for ps, cerrado, grueso in trazos_mm:
        cv2.polylines(c, [np.array([px(p) for p in ps], np.int32)], cerrado,
                      (0, 0, 0) if grueso else (90, 90, 90), 2 if grueso else 1, cv2.LINE_AA)
    return c


# Altura en 3D de las piezas de mobiliario (su caja), por palabras del nombre;
# la primera que aparece manda.
ALTURAS = [
    ("alfombra", 0.01), ("felpudo", 0.01), ("vista frontal", 0.8), ("cama", 0.55),
    ("cuna", 0.9), ("daybed", 0.45), ("sofá", 0.8), ("butaca", 0.8), ("sillón", 0.8),
    ("silla", 0.85), ("taburete", 0.65), ("puf", 0.42), ("banco", 0.45),
    ("mesa de centro", 0.4), ("mesas de centro", 0.4), ("mesa auxiliar", 0.5),
    ("mesita", 0.5), ("mesa", 0.75), ("bench", 0.75), ("armario", 2.1),
    ("aparador", 0.8), ("cómoda", 0.9), ("cajonera", 0.6), ("planero", 0.9),
    ("mueble de tv", 0.5), ("consola", 0.85), ("perchero", 1.8), ("inodoro", 0.8),
    ("bidé", 0.4), ("bañera", 0.6), ("ducha", 0.05), ("lavabo", 0.85),
    ("encimera", 0.9), ("lavadora", 0.85), ("tendedero", 1.0), ("fregadero", 0.9),
    ("placa", 0.9), ("isla", 0.9), ("tumbona", 0.4), ("sombrilla", 2.3),
    ("hamaca", 1.0), ("árbol", 1.8), ("palmera", 1.6), ("jardinera", 0.9),
    ("helecho", 1.0), ("monstera", 1.1), ("potus", 0.9), ("maceta", 0.6),
    ("lámpara", 1.6), ("turismo", 1.5), ("suv", 1.7), ("utilitario", 1.5),
    ("scooter", 1.2), ("bicicleta", 1.0), ("patinete", 1.1),
]

CABECERA_ARCHISIM = """# Biblioteca 2D de ArchiSim: símbolos de planta dibujados por AD5.
# Escrito por scripts/biblioteca_2d.py; no se edita a mano.
# S|id|nombre|estancia|capa|pared|ancho|fondo|alto   (m; pared 1: va contra la pared, que está abajo)
# M|x,y;dx,dy…   máscara blanca (décimas de mm, centro de la caja en el origen;
#                el primer punto entero y los demás como diferencia con el anterior)
# C|z|x,y;…    línea de contorno (z 1: cerrada), D|z|… línea de detalle
"""


def linea_archisim(ident, nombre, cat, capa, pared, trazos, masc, caja):
    """Una pieza para la biblioteca de ArchiSim: en su sistema la pared va
    en y = 0 (abajo), así que lo que va contra la pared se gira media vuelta."""
    cx, cy = (caja[0] + caja[2]) / 2, (caja[1] + caja[3]) / 2
    giro = -1 if pared in GIRO else 1
    def pts(ps):  # el primero entero, los demás como diferencia con el anterior
        q = [(round(giro * (p[0] - cx) * 10), round(giro * (p[1] - cy) * 10)) for p in ps]
        return ";".join(f"{x},{y}" if i == 0 else f"{x - q[i - 1][0]},{y - q[i - 1][1]}"
                        for i, (x, y) in enumerate(q))
    ancho, fondo = (caja[2] - caja[0]) / 1000, (caja[3] - caja[1]) / 1000
    n = nombre.lower()
    if capa == "personas":
        alto = 0.01
    elif capa == "objetos":
        alto = 0.05
    else:
        alto = next((h for k, h in ALTURAS if k in n), 0.75)
    out = [f"S|{ident}|{nombre}|{cat}|{capa}|{int(pared in GIRO)}|{ancho:.3f}|{fondo:.3f}|{alto}\n"]
    for m in masc:
        out.append("M|" + pts(m) + "\n")
    for ps, cerrado, grueso in trazos:
        out.append(("C" if grueso else "D") + f"|{int(cerrado)}|" + pts(ps) + "\n")
    return "".join(out)


def construir(entrada, nombres_json, salida):
    nombres = json.load(open(nombres_json, encoding="utf-8"))
    dir_dxf = os.path.join(salida, "Símbolos de planta")
    os.makedirs(dir_dxf, exist_ok=True)
    catalogo = []
    # ArchiSim toma un DXF de un solo bloque como un dibujo suelto, no como
    # biblioteca: la lámina de una sola pieza va en el DXF de la siguiente
    # de su estancia, debajo.
    datos = []  # la biblioteca para ArchiSim (biblioteca_2d.txt)
    pendiente = {}  # estancia → (doc, desplazamiento en y, códigos, entradas del catálogo)
    for ruta, cat, nombre_lam in laminas(entrada):
        cod = codigo_lamina(nombre_lam)
        tinta = tinta_de(ruta)
        piezas, conjuntos = separar(tinta)
        capa_def = capa_lamina(nombre_lam)
        doc, y_off, codigos, mias = pendiente.pop(cat, (None, 0.0, [], []))
        doc = doc or nuevo_dxf()
        codigos = codigos + [cod]
        msp = doc.modelspace()
        celdas = []
        hojas = []
        # piezas que la separación partió: se unen a la que las nombra («unir»)
        unidas = set()
        for i, (reg, st) in enumerate(piezas):
            otras = nombres.get(f"{cod}-{i + 1:02d}", {}).get("unir", [])
            for o in otras:
                j = int(o) - 1
                r2, s2 = piezas[j]
                x0, y0 = min(st[0], s2[0]), min(st[1], s2[1])
                x1 = max(st[0] + st[2], s2[0] + s2[2])
                y1 = max(st[1] + st[3], s2[1] + s2[3])
                st = np.array([x0, y0, x1 - x0, y1 - y0, st[4] + s2[4]])
                reg = reg | r2
                unidas.add(j)
            piezas[i] = (reg, st)
        # escala de cada pieza nombrada con medida; la de la lámina, su mediana
        escalas = {}
        for i, (_, st) in enumerate(piezas, 1):
            n = nombres.get(f"{cod}-{i:02d}", {})
            if n.get("mm"):
                escalas[i - 1] = n["mm"] / max(st[2], st[3])
        media = float(np.median(list(escalas.values()))) if escalas else 0.5
        trabajo = [(f"{cod}-{i:02d}", reg, st, [i - 1]) for i, (reg, st) in enumerate(piezas, 1)
                   if i - 1 not in unidas]
        trabajo += [(f"{cod}-C{i}", reg, st, d) for i, (reg, st, d) in enumerate(conjuntos, 1)]
        for ident, reg, st, dentro in trabajo:
            n = nombres.get(ident, {})
            if n.get("fuera"):
                continue
            conjunto = "-C" in ident
            mm_px = escalas.get(dentro[0]) if not conjunto else None
            if conjunto and n.get("mm"):
                mm_px = n["mm"] / max(st[2], st[3])
            if mm_px is None:
                vals = [escalas[d] for d in dentro if d in escalas]
                mm_px = float(np.median(vals)) if vals else media
            if conjunto:
                reg = reg & np.any([piezas[d][0] for d in dentro], axis=0)
            pared = n.get("pared")
            trazos, masc, caja = pieza_en_mm(reg, st, tinta, mm_px, pared)
            nombre = n.get("nombre") or (
                "Conjunto: " + ", ".join(nombres.get(f"{cod}-{d + 1:02d}", {}).get("nombre", "?") for d in dentro)
                if conjunto else ident)
            capa = n.get("capa", capa_def)
            carpeta = slug(cat)
            os.makedirs(os.path.join(salida, "svg", carpeta), exist_ok=True)
            archivo = f"svg/{carpeta}/{ident}.svg"
            with open(os.path.join(salida, archivo), "w", encoding="utf-8") as f:
                f.write(svg_de(ident, nombre, trazos, masc, caja))
            bloque_dxf(doc, ident, trazos, masc)
            # en el DXF, cada bloque donde estaba en la lámina (mm de la lámina)
            x, y, w, h = st[:4]
            msp.add_blockref(ident, (round((x + w / 2) * media, 1), round(y_off - (y + h / 2) * media, 1)),
                             dxfattribs={"layer": "0"})
            ancho, fondo = caja[2] - caja[0], caja[3] - caja[1]
            catalogo.append({
                "id": ident, "nombre": nombre, "categoria": cat, "lamina": nombre_lam,
                "capa": capa, "orden": CAPAS.get(capa, 10),
                "tipo": "conjunto" if conjunto else "pieza",
                "piezas": [f"{cod}-{d + 1:02d}" for d in dentro] if conjunto else None,
                "medidasMm": {"ancho": round(ancho), "fondo": round(fondo)},
                "medidaDada": bool(n.get("mm")),
                "insercion": "pared" if pared in GIRO else "centro",
                "svg": archivo,
                "bloque": ident,
            })
            datos.append(linea_archisim(ident, nombre, cat, capa, pared, trazos, masc, caja))
            celdas.append(control(trazos, masc, caja, None))
            hojas.append(ident)
        mias = mias + catalogo[len(catalogo) - len(hojas):]
        if len(mias) < 2:
            pendiente[cat] = (doc, y_off - tinta.shape[0] * media - 2000, codigos, mias)
        else:
            fichero = f"{cat} - {' y '.join(codigos)}.dxf"
            doc.saveas(os.path.join(dir_dxf, fichero))
            for e in mias:
                e["dxf"] = "Símbolos de planta/" + fichero
        if celdas:
            os.makedirs(os.path.join(salida, "control"), exist_ok=True)
            cols = 6
            vacio = np.full_like(celdas[0], 255)
            for c, i in zip(celdas, hojas):
                cv2.putText(c, i, (4, 252), cv2.FONT_HERSHEY_SIMPLEX, 0.45, (0, 0, 200), 1)
            celdas += [vacio] * (-len(celdas) % cols)
            filas = [np.hstack(celdas[i:i + cols]) for i in range(0, len(celdas), cols)]
            cv2.imwrite(os.path.join(salida, "control", cod + ".png"), np.vstack(filas))
        print(f"{cod}: {len(hojas)} símbolos, escala media {media:.2f} mm/px")
    for cat, (doc, _, codigos, mias) in pendiente.items():  # una sola pieza en su estancia
        fichero = f"{cat} - {' y '.join(codigos)}.dxf"
        doc.saveas(os.path.join(dir_dxf, fichero))
        for e in mias:
            e["dxf"] = "Símbolos de planta/" + fichero
    with open(os.path.join(salida, "biblioteca_2d.txt"), "w", encoding="utf-8") as f:
        f.write(CABECERA_ARCHISIM)
        f.write("".join(datos))
    with open(os.path.join(salida, "catalogo.json"), "w", encoding="utf-8") as f:
        json.dump(catalogo, f, ensure_ascii=False, indent=1)
    print(len(catalogo), "símbolos en total")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "hojas":
        orden_hojas(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 5 and sys.argv[1] == "construir":
        construir(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        print(__doc__)
        sys.exit(1)
