#!/usr/bin/env python3
"""Lo que NO depende del hardware en un weights.rs: por cada función, el proof estimado,
las lecturas y las escrituras. Con --base añade el peso base (ref_time, picosegundos).

    python3 forma.py weights.rs            -> «nombre proof=P reads=R writes=W» por línea
    python3 forma.py --tabla r1.rs r2.rs…  -> el peso base de cada función en cada tanda,
                                              con el mínimo, el máximo y su separación
"""
import re, sys

DEF = re.compile(r"fn (\w+)\(\) -> Weight \{(.*?)\n\t\}", re.S)


def n(m):
    return int(m.group(1).replace("_", "")) if m else 0


def funciones(ruta):
    texto = open(ruta).read()
    vistas = {}
    for m in DEF.finditer(texto):
        nombre, cuerpo = m.group(1), m.group(2)
        if nombre in vistas:  # el segundo impl (para ()) repite las mismas cifras
            continue
        vistas[nombre] = {
            "base": n(re.search(r"Weight::from_parts\(([\d_]+), 0\)", cuerpo)),
            "proof": n(re.search(r"Weight::from_parts\(0, ([\d_]+)\)", cuerpo)),
            "reads": n(re.search(r"reads\(([\d_]+)_u64\)", cuerpo)),
            "writes": n(re.search(r"writes\(([\d_]+)_u64\)", cuerpo)),
        }
    if not vistas:
        sys.exit(f"{ruta}: no encuentro ninguna función de pesos")
    return vistas


def main():
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    if args[0] == "--tabla":
        tandas = [funciones(r) for r in args[1:]]
        peor = 0.0
        for nombre in tandas[0]:
            bases = [t[nombre]["base"] for t in tandas]
            sep = 100.0 * (max(bases) - min(bases)) / min(bases) if min(bases) else 0.0
            peor = max(peor, sep)
            print(f"{nombre:28s} " + " ".join(f"{b/1e6:9.2f}" for b in bases)
                  + f"  µs · mín {min(bases)/1e6:.2f} · máx {max(bases)/1e6:.2f} · separación {sep:.1f} %")
        print(f"la mayor separación entre tandas: {peor:.1f} %")
        return
    for nombre, f in funciones(args[0]).items():
        print(f"{nombre} proof={f['proof']} reads={f['reads']} writes={f['writes']}")


main()
