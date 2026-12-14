#!/usr/bin/env python3
"""Pone a tamaño real las personas y los animales de la Biblioteca 2D.

Las láminas se midieron a ojo por su lado mayor y muchas personas quedaron
grandes (una persona de pie vista desde arriba ocupa unos 55-65 cm; su
cabeza, unos 19 cm). Este guion escala cada dibujo de la lista por su lado
mayor, en `crates/archisim-symbols/data/biblioteca_2d.txt` (máscara y
líneas, alrededor del centro de su caja) y en
`scripts/biblioteca_2d_nombres.json` (su «mm»), para que una vuelta de
`biblioteca_2d.py construir` dé lo mismo.

    python3 scripts/biblioteca_2d_escala.py
"""
import json
import os

AQUI = os.path.dirname(os.path.abspath(__file__))
DATOS = os.path.join(AQUI, "..", "crates", "archisim-symbols", "data", "biblioteca_2d.txt")
NOMBRES = os.path.join(AQUI, "biblioteca_2d_nombres.json")

# Lado mayor real, en mm.
MM = {
    "1D-01": 700, "1D-02": 720, "1D-05": 700, "1D-06": 690,
    "1H-01": 700, "1H-02": 650, "1H-04": 750,
    "15C-C-01": 750, "15C-C-02": 650, "15C-C-03": 700, "15C-C-04": 600,
    "15C-01": 750, "15C-02": 650, "15C-03": 700, "15C-04": 600,
    "15X-01": 750, "15X-02": 700, "15X-03": 750, "15X-04": 550,
    "16C-01": 650, "16C-02": 750, "16C-03": 650, "16C-04": 700,
    "17C-01": 950, "17C-03": 1100, "17C-04": 650,
    "18C-01": 750, "18C-02": 650, "18C-03": 700, "18C-04": 900,
    "18E-02": 700, "18E-03": 650, "18E-04": 1000,
    "19C-01": 550, "19C-02": 1100, "19C-06": 650, "19C-07": 500,
    "19D-01": 600, "19D-02": 600, "19D-04": 450, "19D-05": 500,
    "19E-01": 900, "19E-02": 550, "19E-03": 800, "19E-04": 400,
    "2D-01": 900, "2D-04": 800,
    "20C-01": 650, "20C-02": 650, "20C-03": 900, "20C-04": 650,
    "3D-AC-01": 650, "3D-AC-02": 650, "3D-AC-03": 650, "3D-AC-04": 650,
    "3D-01": 600, "3D-02": 650, "3D-03": 600, "3D-04": 650,
    "3E-01": 650, "3E-02": 600, "3E-04": 700,
    "4D-01": 650, "4D-02": 600, "4D-03": 1100, "4D-04": 650,
    "4E-03": 800, "4E-04": 1200,
    "5D-04": 700,
    "6D-01": 600, "6D-02": 750, "6D-03": 750,
    "7A-01": 650, "7A-02": 650, "7A-03": 700, "7A-04": 650,
    "7B-01": 600, "7B-02": 600, "7B-03": 600, "7B-04": 600, "7B-05": 600,
    "7B-C1": 1100, "7C-02": 800, "7C-04": 650,
    "8A-01": 850, "8A-03": 450, "8A-04": 650, "8A-05": 500, "8A-06": 350,
    "9B-A1-15": 800,
}
# Conjuntos: la escala de su pieza principal.
CON = {"19C-C1": "19C-01", "19D-C1": "19D-02"}


def escala(texto, f):
    """Una línea M/C/D con sus puntos por f (el primero entero, los demás
    como diferencia: los dos se escalan igual)."""
    partes = texto.split("|")
    pts = []
    for t in partes[-1].split(";"):
        if not t:
            continue
        a, b = t.split(",")
        pts.append(f"{round(int(a) * f)},{round(int(b) * f)}")
    partes[-1] = ";".join(pts)
    return "|".join(partes)


def main():
    lineas = open(DATOS, encoding="utf-8").read().split("\n")
    lados = {}
    for l in lineas:
        if l.startswith("S|"):
            p = l.split("|")
            lados[p[1]] = max(float(p[6]), float(p[7]))
    factores = {k: v / 1000 / lados[k] for k, v in MM.items() if k in lados}
    for k, base in CON.items():
        if k in lados and base in factores:
            factores[k] = factores[base]
    out, f = [], None
    for l in lineas:
        if l.startswith("S|"):
            p = l.split("|")
            f = factores.get(p[1])
            if f and abs(f - 1) > 0.005:
                for i in (6, 7):
                    p[i] = f"{float(p[i]) * f:.3f}"
                l = "|".join(p)
            else:
                f = None
        elif f and l[:2] in ("M|", "C|", "D|"):
            l = escala(l, f)
        out.append(l)
    open(DATOS, "w", encoding="utf-8").write("\n".join(out))
    nombres = json.load(open(NOMBRES, encoding="utf-8"))
    for k, v in MM.items():
        if k in nombres:
            nombres[k]["mm"] = v
    json.dump(nombres, open(NOMBRES, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(f"{sum(1 for f in factores.values() if abs(f - 1) > 0.005)} dibujos escalados")


if __name__ == "__main__":
    main()
