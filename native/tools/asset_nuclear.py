#!/usr/bin/env python3
"""Nuclear plant: textures and import with the shared kit.

The geometry predates asset_kit.py and stays in generate_nuclear_asset.py.
"""

from asset_kit import run_pipeline
from generate_nuclear_asset import MATERIALS as SOURCE, MAX_TRIANGLES, build_model


def as_hex(color):
    return "#" + "".join(f"{round(c * 255):02X}" for c in color)


MATERIALS = {name: {k: as_hex(v) if isinstance(v, tuple) else v for k, v in spec.items()}
             for name, spec in SOURCE.items()}

if __name__ == "__main__":
    run_pipeline("nuclear", "GEONEXUS - CENTRALE NUCLEARE", None, lambda _plan: build_model(),
                 MATERIALS, MAX_TRIANGLES, soil="#57503F")
