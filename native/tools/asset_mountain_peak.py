#!/usr/bin/env python3
"""Alpine massif with a snow cap (slot `mountain_peak`); can be turned to any heading.

Run the phases in order from `native/`:
python tools/asset_mountain_peak.py plan | geometry | texture | import
"""

from asset_kit import run_pipeline
from mountain_kit import build_mountain, mountain_materials, mountain_plan

BUDGET = 3000  # scattered along every range

PLAN = mountain_plan(
    site_outline=((4, 44), (14, 24), (30, 12), (50, 5), (70, 10), (87, 24), (96, 46), (90, 68),
                  (74, 86), (52, 95), (30, 89), (12, 70)),
    crest=((4, 44), (20, 48), (34, 42), (50, 52), (64, 58), (80, 50), (96, 46)),
    profile=((4, 0), (20, 30), (31, 54), (38, 46), (50, 70), (58, 55), (67, 62), (80, 28), (96, 0)),
    spurs=(((34, 42), (28, 15)), ((50, 52), (54, 9)), ((50, 52), (42, 90)), ((67, 57), (80, 22)), ((67, 57), (70, 85))),
    woods=((17, 34, 7), (40, 13, 6), (68, 16, 6), (88, 40, 6), (84, 66, 6), (22, 72, 7), (56, 88, 5)),
    levels=(13, 38),
)


def build(plan):
    return build_mountain("mountain_peak", plan, seed=11, columns=36, rows=24, trees=230, tree_size=0.034)


if __name__ == "__main__":
    run_pipeline("mountain_peak", "GEONEXUS - PICCO ALPINO", PLAN, build,
                 mountain_materials("mountain_peak"), BUDGET, resolution=1024)
