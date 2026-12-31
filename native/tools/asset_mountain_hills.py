#!/usr/bin/env python3
"""Low wooded hills, the foothills of a range (slot `mountain_hills`); can be turned to any heading.

Run the phases in order from `native/`:
python tools/asset_mountain_hills.py plan | geometry | texture | import
"""

from asset_kit import run_pipeline
from mountain_kit import build_mountain, mountain_materials, mountain_plan

BUDGET = 3000  # scattered along every range

PLAN = mountain_plan(
    site_outline=((3, 48), (12, 30), (30, 18), (52, 14), (74, 20), (91, 34), (97, 52), (88, 70),
                  (68, 82), (44, 85), (22, 77), (8, 64)),
    crest=((3, 48), (22, 46), (40, 54), (60, 48), (80, 52), (97, 52)),
    profile=((3, 0), (15, 11), (27, 20), (40, 14), (56, 27), (70, 17), (80, 19), (97, 0)),
    spurs=(((27, 48), (24, 24)), ((56, 49), (64, 20)), ((56, 49), (46, 80)), ((80, 52), (80, 74))),
    woods=((20, 40, 9), (30, 66, 8), (45, 28, 8), (62, 40, 9), (80, 42, 7), (66, 68, 8), (47, 60, 6)),
    levels=(22,),
)


def build(plan):
    return build_mountain("mountain_hills", plan, seed=5, columns=34, rows=20, trees=260, tree_size=0.032, woodland=0.12, carve=0.22, soften=0.20)


if __name__ == "__main__":
    run_pipeline("mountain_hills", "GEONEXUS - COLLINE BOSCOSE", PLAN, build,
                 mountain_materials("mountain_hills"), BUDGET, resolution=1024)
