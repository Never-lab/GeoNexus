#!/usr/bin/env python3
"""Long ridge, chained along local X to draw a range (slot `mountain_ridge`); can be turned to any heading.

Run the phases in order from `native/`:
python tools/asset_mountain_ridge.py plan | geometry | texture | import
"""

from asset_kit import run_pipeline
from mountain_kit import build_mountain, mountain_materials, mountain_plan

BUDGET = 3000  # scattered along every range

PLAN = mountain_plan(
    site_outline=((1, 50), (10, 36), (26, 28), (44, 24), (62, 27), (80, 30), (92, 38), (99, 50),
                  (91, 63), (74, 72), (56, 77), (38, 74), (20, 70), (8, 62)),
    crest=((1, 50), (14, 52), (30, 47), (46, 52), (62, 48), (80, 53), (99, 50)),
    profile=((1, 0), (10, 20), (20, 36), (27, 30), (38, 50), (46, 36), (57, 46), (66, 34), (76, 40), (88, 19), (99, 0)),
    spurs=(((20, 50), (17, 33)), ((38, 49), (34, 26)), ((38, 49), (44, 74)), ((57, 49), (60, 28)),
           ((76, 52), (82, 32)), ((76, 52), (70, 72)), ((20, 50), (24, 70))),
    woods=((26, 31, 5), (47, 27, 5), (70, 30, 5), (91, 45, 4), (32, 71, 5), (58, 74, 5), (84, 65, 5), (9, 52, 4)),
    levels=(10, 28),
)


def build(plan):
    return build_mountain("mountain_ridge", plan, seed=23, columns=48, rows=18, trees=230, tree_size=0.030)


if __name__ == "__main__":
    run_pipeline("mountain_ridge", "GEONEXUS - CRESTA MONTUOSA", PLAN, build,
                 mountain_materials("mountain_ridge"), BUDGET, resolution=1024)
