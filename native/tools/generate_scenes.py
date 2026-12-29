"""Generate the fictional banners, cards and thumbnails used by artwork.rs.

Places, maps, flags, ships and buildings are invented: no real landmark, map
outline, flag, logo, written word or person may appear in these scenes.

    python tools/generate_scenes.py            # rewrite art_hd/ and art_rgba/
    python tools/generate_scenes.py OUT_DIR    # write PNG previews elsewhere
"""

import math
import random
import re
import sys
from pathlib import Path

from PIL import Image

from art_render import ASSETS, render

VOID, DEEP, NIGHT = "#12171d", "#151b22", "#1d2732"
BRASS, STEEL, GREEN = "#c8ae74", "#7d9cb5", "#6ea87d"
AMBER, RED, VIOLET = "#c99d50", "#c25d5d", "#9588a8"
CREAM = "#ece7da"
FLAGS = [(BRASS, STEEL), (VIOLET, BRASS), (GREEN, STEEL), (STEEL, VIOLET), (AMBER, GREEN), (STEEL, BRASS)]


def mix(a, b, t):
    pa, pb = (tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) for c in (a, b))
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(pa, pb))


class Scene:
    def __init__(self, name, w, h):
        self.name, self.w, self.h = name, w, h
        self.rng = random.Random(name)
        self.defs, self.body, self.n = [], [], 0

    def add(self, *parts):
        self.body.extend(parts)

    def grad(self, stops, vertical=True, radial=None):
        self.n += 1
        s = "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in ((*x, 1)[:3] for x in stops))
        if radial:
            x, y, r = radial
            self.defs.append(f'<radialGradient id="g{self.n}" gradientUnits="userSpaceOnUse" cx="{x}" cy="{y}" r="{r}">{s}</radialGradient>')
        else:
            self.defs.append(f'<linearGradient id="g{self.n}" x1="0" y1="0" x2="{0 if vertical else 1}" y2="{1 if vertical else 0}">{s}</linearGradient>')
        return f"url(#g{self.n})"

    def rect(self, x, y, w, h, fill, extra=""):
        self.add(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="{fill}" {extra}/>')

    def path(self, d, fill="none", extra=""):
        self.add(f'<path d="{d}" fill="{fill}" {extra}/>')

    def line(self, x1, y1, x2, y2, col, sw=1.5, extra=""):
        self.add(f'<path d="M{x1:.1f} {y1:.1f}L{x2:.1f} {y2:.1f}" stroke="{col}" stroke-width="{sw}" fill="none" {extra}/>')

    def glow(self, x, y, r, col, a=0.6):
        self.add(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{self.grad([(0, col, a), (1, col, 0)], radial=(x, y, r))}"/>')

    def sky(self, top, mid, low, horizon=1.0):
        self.rect(0, 0, self.w, self.h * horizon + 1, self.grad([(0, top), (0.6, mid), (1, low)]))

    def stars(self, n, ymax):
        for _ in range(n):
            self.add(f'<circle cx="{self.rng.uniform(0, self.w):.0f}" cy="{self.rng.uniform(0, ymax):.0f}" r="{self.rng.uniform(.5, 1.5):.1f}" fill="{CREAM}" opacity="{self.rng.uniform(.2, .8):.2f}"/>')

    def clouds(self, y, spread, col, n=12, a=0.22):
        for _ in range(n):
            x, rx = self.rng.uniform(0, self.w), self.rng.uniform(70, 230)
            self.add(f'<ellipse cx="{x:.0f}" cy="{y+self.rng.uniform(-spread, spread):.0f}" rx="{rx:.0f}" ry="{rx*.1:.0f}" fill="{col}" opacity="{a}" filter="url(#b9)"/>')

    def skyline(self, base, hmin, hmax, col, lights=None, wmin=26, wmax=58, x0=0, x1=None):
        x, r = x0, self.rng
        while x < (x1 or self.w):
            w, h = r.uniform(wmin, wmax), r.uniform(hmin, hmax)
            self.rect(x, base - h, w, h, self.grad([(0, mix(col, STEEL, 0.16)), (1, col)]))
            cap = r.random()
            if cap < 0.25:
                self.path(f"M{x:.0f} {base-h:.0f}L{x+w:.0f} {base-h-w*.45:.0f}V{base-h+1:.0f}Z", mix(col, STEEL, 0.2))
            elif cap < 0.4:
                self.line(x + w / 2, base - h, x + w / 2, base - h - 26, mix(col, STEEL, 0.35), 2)
            elif cap < 0.55:
                self.rect(x + w * 0.2, base - h - 9, w * 0.6, 10, mix(col, STEEL, 0.12))
            if lights:
                for yy in range(int(base - h + 9), int(base - 5), 9):
                    for i in range(int((w - 8) // 7)):
                        if r.random() < 0.36:
                            self.rect(x + 5 + i * 7, yy, 3.6, 4.6, r.choice(lights), f'opacity="{r.uniform(.4, .95):.2f}"')
            x += w + r.uniform(-3, 9)

    def hills(self, y, amp, col, step=90):
        pts, x = [], -step
        while x < self.w + step * 2:
            pts.append((x, y + self.rng.uniform(-amp, amp)))
            x += step
        d = f"M{pts[0][0]} {self.h}L{pts[0][0]} {pts[0][1]:.0f}"
        for (a, b), (c, e) in zip(pts, pts[1:]):
            d += f"C{(a+c)/2} {b:.0f} {(a+c)/2} {e:.0f} {c} {e:.0f}"
        self.path(d + f"L{pts[-1][0]} {self.h}Z", col)

    def sea(self, y, top, low, sun=None, n=130):
        self.rect(0, y, self.w, self.h - y, self.grad([(0, top), (1, low)]))
        for _ in range(n):
            q = self.rng.random()
            yy = y + 3 + q * (self.h - y)
            ln = 10 + q * 60
            x = self.rng.uniform(0, self.w)
            col, a = mix(top, CREAM, 0.35), 0.2
            if sun is not None and self.rng.random() < 0.6:
                x, col, a = self.rng.gauss(sun, 24 + q * 90), BRASS, 0.5
            self.line(x, yy, x + ln, yy, col, 1 + q * 2.2, f'opacity="{a}" stroke-linecap="round"')

    def land(self, cx, cy, rx, ry, fill, stroke, k=22):
        ph = [self.rng.uniform(0, 6.28) for _ in range(4)]
        pts = []
        for i in range(k * 4):
            a = i / (k * 4) * math.tau
            q = 1 + 0.22 * math.sin(2 * a + ph[0]) + 0.17 * math.sin(3 * a + ph[1]) + 0.1 * math.sin(7 * a + ph[2]) + 0.05 * math.sin(13 * a + ph[3])
            pts.append(f"{cx+rx*q*math.cos(a):.1f} {cy+ry*q*math.sin(a):.1f}")
        self.path("M" + "L".join(pts) + "Z", fill, f'stroke="{stroke}" stroke-width="1.6"')

    def chart(self, x, y, w, h, col, n=22, drift=1.0, bars=True):
        v, pts = 0.25 if drift > 0 else 0.8, []
        for i in range(n):
            v = min(0.97, max(0.05, v + self.rng.uniform(-0.09, 0.09) + drift * 0.62 / n))
            pts.append((x + i * w / (n - 1), y + h - v * h))
        if bars:
            for a, b in pts:
                self.rect(a - w / n * 0.3, b + 12, w / n * 0.6, max(1, y + h - b - 12), col, 'opacity=".25"')
        d = "M" + "L".join(f"{a:.1f} {b:.1f}" for a, b in pts)
        self.path(d, "none", f'stroke="{col}" stroke-width="9" opacity=".25" filter="url(#b4)"')
        self.path(d, "none", f'stroke="{col}" stroke-width="3" stroke-linejoin="round"')
        self.add(f'<circle cx="{pts[-1][0]:.1f}" cy="{pts[-1][1]:.1f}" r="5" fill="{CREAM}"/>')

    def person(self, x, y, s, col, rim=None):
        """Anonymous standing silhouette seen from behind; (x, y) = neck."""
        self.path(f"M{x-20*s:.1f} {y+62*s:.1f}C{x-22*s:.1f} {y+16*s:.1f} {x-14*s:.1f} {y+7*s:.1f} {x-5*s:.1f} {y+4*s:.1f}V{y-3*s:.1f}H{x+5*s:.1f}V{y+4*s:.1f}C{x+14*s:.1f} {y+7*s:.1f} {x+22*s:.1f} {y+16*s:.1f} {x+20*s:.1f} {y+62*s:.1f}Z", col)
        self.add(f'<ellipse cx="{x:.1f}" cy="{y-11*s:.1f}" rx="{8*s:.1f}" ry="{10*s:.1f}" fill="{col}"/>')
        if rim:
            self.path(f"M{x-13*s:.1f} {y+8*s:.1f}C{x-7*s:.1f} {y+4*s:.1f} {x-6*s:.1f} {y+2*s:.1f} {x-7.4*s:.1f} {y-9*s:.1f}C{x-7*s:.1f} {y-19*s:.1f} {x+3*s:.1f} {y-24*s:.1f} {x+6*s:.1f} {y-18*s:.1f}", "none", f'stroke="{rim}" stroke-width="{max(1, 1.6*s):.1f}" opacity=".75"')

    def flag(self, x, y, h, i, s=1.0):
        a, b = FLAGS[i % len(FLAGS)]
        w = 30 * s
        self.line(x, y - h, x, y, BRASS, 2.4 * s)
        self.add(f'<circle cx="{x}" cy="{y-h-3*s}" r="{3.4*s}" fill="{BRASS}"/>')
        self.path(f"M{x} {y-h+3*s}C{x+w*.6} {y-h+2*s} {x+w} {y-h+10*s} {x+w*.8} {y-h*.28}C{x+w*.55} {y-h*.2} {x+w*.25} {y-h*.3} {x} {y-h*.22}Z", mix(a, VOID, 0.18))
        self.path(f"M{x+w*.3} {y-h+3*s}C{x+w*.55} {y-h*.6} {x+w*.45} {y-h*.5} {x+w*.4} {y-h*.25}L{x+w*.62} {y-h*.25}C{x+w*.72} {y-h*.55} {x+w*.78} {y-h*.7} {x+w*.66} {y-h+5*s}Z", mix(b, VOID, 0.14))

    def turbine(self, x, y, h, col, turn):
        self.path(f"M{x-h*.018:.1f} {y}L{x-h*.009:.1f} {y-h}H{x+h*.009:.1f}L{x+h*.018:.1f} {y}Z", col)
        for k in range(3):
            a = math.radians(turn + k * 120)
            bx, by = math.sin(a), -math.cos(a)
            L = h * 0.52
            self.path(f"M{x-by*h*.013:.1f} {y-h+bx*h*.013:.1f}L{x+bx*L:.1f} {y-h+by*L:.1f}L{x+by*h*.013:.1f} {y-h-bx*h*.013:.1f}Z", col)
        self.add(f'<circle cx="{x}" cy="{y-h}" r="{h*.02:.1f}" fill="{CREAM}"/>')

    def pylon(self, x, y, h, col):
        w = h * 0.17
        d = f"M{x-w} {y}L{x-w*.25} {y-h}H{x+w*.25}L{x+w} {y}"
        for i in range(5):
            a, b = i / 5, (i + 1) / 5
            wa, wb = w * (1 - a * 0.75), w * (1 - b * 0.75)
            d += f"M{x-wa:.1f} {y-h*a:.1f}L{x+wb:.1f} {y-h*b:.1f}M{x+wa:.1f} {y-h*a:.1f}L{x-wb:.1f} {y-h*b:.1f}"
        for q, r in ((0.72, 2.0), (0.88, 1.5)):
            d += f"M{x-w*r:.1f} {y-h*q:.1f}H{x+w*r:.1f}"
        self.path(d, "none", f'stroke="{col}" stroke-width="{max(1.2, h*.012):.1f}"')

    def cooling(self, x, y, h, col, steam=True):
        w = h * 0.42
        if steam:
            for i in range(9):
                self.add(f'<ellipse cx="{x+i*h*.13:.0f}" cy="{y-h-8-i*h*.09:.0f}" rx="{w*(.6+i*.11):.0f}" ry="{h*(.1+i*.014):.0f}" fill="{CREAM}" opacity="{.3-i*.028:.2f}" filter="url(#b9)"/>')
        self.path(f"M{x-w} {y}C{x-w*.55} {y-h*.5} {x-w*.55} {y-h*.72} {x-w*.68} {y-h}H{x+w*.68}C{x+w*.55} {y-h*.72} {x+w*.55} {y-h*.5} {x+w} {y}Z", self.grad([(0, mix(col, BRASS, 0.42)), (0.45, col), (1, mix(col, VOID, 0.6))], vertical=False))
        self.add(f'<ellipse cx="{x}" cy="{y-h}" rx="{w*.68:.1f}" ry="{h*.035:.1f}" fill="{mix(col, VOID, .5)}"/>')

    def warship(self, x, y, s, col):
        self.path(f"M{x-150*s} {y-24*s}L{x-132*s} {y}H{x+118*s}L{x+160*s} {y-32*s}H{x+60*s}L{x+52*s} {y-26*s}Z", self.grad([(0, mix(col, STEEL, 0.4)), (1, col)]))
        self.path(f"M{x-86*s} {y-25*s}L{x-78*s} {y-52*s}H{x-34*s}L{x-28*s} {y-38*s}H{x-8*s}L{x+2*s} {y-70*s}H{x+34*s}L{x+48*s} {y-26*s}Z", mix(col, STEEL, 0.24))
        self.path(f"M{x+12*s} {y-70*s}L{x+17*s} {y-108*s}H{x+21*s}L{x+27*s} {y-70*s}Z", mix(col, STEEL, 0.34))
        self.line(x + 6 * s, y - 92 * s, x + 32 * s, y - 92 * s, mix(col, STEEL, 0.5), 2.4 * s)
        self.path(f"M{x+74*s} {y-32*s}v{-11*s}h{17*s}l{6*s} {11*s}Z", mix(col, STEEL, 0.36))
        self.line(x + 88 * s, y - 40 * s, x + 122 * s, y - 45 * s, mix(col, STEEL, 0.45), 2.6 * s)
        for i in range(5):
            self.rect(x + (4 + i * 7) * s, y - 62 * s, 4 * s, 3.4 * s, AMBER, 'opacity=".85"')
        self.path(f"M{x-160*s} {y+1}Q{x} {y+9*s} {x+172*s} {y-2}L{x+120*s} {y+6*s}Q{x} {y+15*s} {x-190*s} {y+6*s}Z", CREAM, 'opacity=".35"')

    def carrier(self, x, y, s, col):
        self.path(f"M{x-250*s} {y-36*s}H{x+262*s}L{x+196*s} {y}H{x-226*s}Z", self.grad([(0, mix(col, STEEL, 0.4)), (1, col)]))
        self.path(f"M{x-262*s} {y-44*s}H{x+274*s}L{x+262*s} {y-34*s}H{x-252*s}Z", mix(col, STEEL, 0.5))
        self.path(f"M{x+20*s} {y-44*s}V{y-92*s}H{x+38*s}V{y-108*s}H{x+74*s}L{x+88*s} {y-44*s}Z", mix(col, STEEL, 0.3))
        self.path(f"M{x+48*s} {y-108*s}V{y-150*s}h{4*s}V{y-108*s}Z M{x+36*s} {y-132*s}h{28*s}v{3*s}h{-28*s}Z", mix(col, STEEL, 0.45))
        for i in range(6):
            self.rect(x + (42 + i * 6) * s, y - 102 * s, 4 * s, 3.4 * s, AMBER, 'opacity=".85"')
        for i in range(6):
            q = x + (-215 + i * 36) * s
            self.path(f"M{q} {y-45*s}l{24*s} {-7*s}l{4*s} {7*s}Z M{q} {y-45*s}l{-2*s} {-10*s}l{6*s} {8*s}Z", mix(col, VOID, 0.25))
        self.path(f"M{x-262*s} {y}Q{x} {y+10*s} {x+240*s} {y-3}L{x+190*s} {y+7*s}Q{x} {y+17*s} {x-300*s} {y+7*s}Z", CREAM, 'opacity=".32"')

    def jet(self, x, y, s, col, trail=True):
        if trail:
            self.line(x - 160 * s, y + 40 * s, x - 16 * s, y + 4 * s, CREAM, 2.4 * s, 'opacity=".25" stroke-linecap="round"')
        self.add(f'<g transform="translate({x} {y}) rotate(-14) scale({s})"><path d="M30 0L10 -4L-2 -20H-9L-5 -4L-16 -3L-22 -10H-26L-24 0L-26 10H-22L-16 3L-5 4L-9 20H-2L10 4Z" fill="{col}"/></g>')

    def tanker(self, x, y, s, col):
        self.path(f"M{x-170*s} {y-22*s}L{x-156*s} {y}H{x+146*s}L{x+168*s} {y-26*s}Z", self.grad([(0, mix(RED, VOID, 0.45)), (0.4, col), (1, col)]))
        self.path(f"M{x-160*s} {y-22*s}V{y-62*s}H{x-122*s}V{y-22*s}Z M{x-168*s} {y-62*s}H{x-114*s}V{y-55*s}H{x-168*s}Z", mix(col, CREAM, 0.42))
        for i in range(4):
            self.add(f'<path d="M{x+(-98+i*58)*s} {y-22*s}a{25*s} {25*s} 0 0 1 {50*s} 0Z" fill="{mix(col, BRASS, .5)}"/>')
        for i in range(4):
            self.rect(x + (-156 + i * 9) * s, y - 51 * s, 5 * s, 4 * s, AMBER)

    def rig(self, x, y, s, col):
        for q in (-44, 40):
            self.path(f"M{x+q*s} {y}l{6*s} {-62*s}h{6*s}l{4*s} {62*s}Z", col)
        self.line(x - 38 * s, y, x + 46 * s, y - 60 * s, col, 3 * s)
        self.line(x + 46 * s, y, x - 38 * s, y - 60 * s, col, 3 * s)
        self.rect(x - 58 * s, y - 84 * s, 120 * s, 24 * s, mix(col, STEEL, 0.2))
        self.pylon(x - 8 * s, y - 84 * s, 88 * s, mix(col, STEEL, 0.4))
        self.line(x + 50 * s, y - 84 * s, x + 92 * s, y - 120 * s, mix(col, STEEL, 0.4), 3 * s)
        self.glow(x + 94 * s, y - 128 * s, 44 * s, AMBER, 0.8)
        self.path(f"M{x+94*s} {y-120*s}c{-9*s} {-12*s} {2*s} {-18*s} {2*s} {-30*s}c{12*s} {12*s} {9*s} {24*s} {-2*s} {30*s}Z", CREAM)
        for i in range(9):
            self.rect(x + (-50 + i * 12) * s, y - 74 * s, 5 * s, 4 * s, AMBER)

    def radome(self, x, y, r):
        self.path(f"M{x-r*.5} {y}V{y-r*.7}H{x+r*.5}V{y}Z", mix(NIGHT, STEEL, 0.2))
        self.add(f'<circle cx="{x}" cy="{y-r*1.2}" r="{r}" fill="{self.grad([(0, mix(CREAM, STEEL, .15)), (.6, mix(STEEL, NIGHT, .35)), (1, mix(NIGHT, STEEL, .1))], radial=(x-r*.4, y-r*1.6, r*1.7))}"/>')
        for k in (0.35, 0.75):
            self.add(f'<ellipse cx="{x}" cy="{y-r*1.2}" rx="{r*k}" ry="{r}" fill="none" stroke="{VOID}" stroke-width="1" opacity=".35"/><ellipse cx="{x}" cy="{y-r*1.2}" rx="{r}" ry="{r*k}" fill="none" stroke="{VOID}" stroke-width="1" opacity=".3"/>')

    def dish(self, x, y, s, flip=1):
        self.path(f"M{x-10*s} {y}L{x-3*s} {y-46*s}H{x+3*s}L{x+10*s} {y}Z", mix(NIGHT, STEEL, 0.35))
        self.add(f'<g transform="translate({x} {y-52*s}) rotate({-38*flip})"><ellipse rx="{46*s}" ry="{15*s}" fill="{mix(STEEL, CREAM, .3)}"/><path d="M{-46*s} 0A{46*s} {34*s} 0 0 0 {46*s} 0Z" fill="{mix(STEEL, NIGHT, .5)}"/><path d="M{-20*s} {-4*s}L0 {-40*s}L{20*s} {-4*s}" stroke="{CREAM}" stroke-width="{1.8*s}" fill="none"/><circle cy="{-40*s}" r="{3.4*s}" fill="{BRASS}"/></g>')

    def temple(self, cx, y, w, h, col, n=8):
        lite = mix(col, CREAM, 0.42)
        for i in range(4):
            self.rect(cx - w / 2 - 34 + i * 9, y - 7 * (i + 1), w + 68 - i * 18, 8, mix(lite, VOID, 0.42 - i * 0.07))
        b = y - 28
        self.rect(cx - w / 2, b - h, w, h, mix(col, VOID, 0.45))
        self.rect(cx - 20, b - h * 0.62, 40, h * 0.62, self.grad([(0, AMBER), (1, mix(AMBER, VOID, 0.45))]))
        cw = w / n * 0.36
        for i in range(n):
            x = cx - w / 2 + (i + 0.5) * w / n - cw / 2
            self.rect(x, b - h, cw, h, self.grad([(0, lite), (0.5, mix(lite, col, 0.4)), (1, mix(col, VOID, 0.3))], vertical=False))
            self.rect(x - 4, b - h, cw + 8, 6, lite)
            self.rect(x - 4, b - 6, cw + 8, 6, mix(lite, VOID, 0.2))
        self.rect(cx - w / 2 - 12, b - h - 20, w + 24, 20, mix(lite, VOID, 0.12))
        self.path(f"M{cx-w/2-18} {b-h-20}L{cx} {b-h-20-w*.16}L{cx+w/2+18} {b-h-20}Z", mix(lite, VOID, 0.22))
        self.path(f"M{cx-w/2+22} {b-h-25}L{cx} {b-h-20-w*.125}L{cx+w/2-22} {b-h-25}Z", mix(col, VOID, 0.2))
        self.add(f'<circle cx="{cx}" cy="{b-h-20-w*.052:.1f}" r="{w*.026:.1f}" fill="{BRASS}"/>')

    def hemicycle(self, cx, cy, r0, r1, rows, squash=0.42, warm=BRASS):
        for k in range(rows - 1, -1, -1):
            r = r0 + (r1 - r0) * k / (rows - 1)
            n = int(r * math.pi / 26)
            self.path(f"M{cx-r-9:.0f} {cy}A{r+9:.0f} {(r+9)*squash:.0f} 0 0 1 {cx+r+9:.0f} {cy}", "none", f'stroke="{mix("#5a412c", VOID, .25+.4*k/rows)}" stroke-width="{12+k*1.4:.0f}"')
            for i in range(1, n):
                a = math.pi * i / n
                x, y = cx - r * math.cos(a), cy - r * squash * math.sin(a)
                s = 0.55 + 0.35 * (1 - math.sin(a)) + 0.05 * (rows - k)
                self.path(f"M{x-8*s:.1f} {y+6*s:.1f}V{y-7*s:.1f}q{8*s:.1f} {-6*s:.1f} {16*s:.1f} 0V{y+6*s:.1f}Z", mix("#7b3a3c", VOID, 0.12 + 0.4 * k / rows))
                if self.rng.random() < 0.16:
                    self.add(f'<circle cx="{x:.1f}" cy="{y+9*s:.1f}" r="2" fill="{warm}"/>')

    def hall(self, n=9, base=0.62):
        """Curved chamber wall with invented pilasters and warm sconces."""
        w, h = self.w, self.h
        self.rect(0, 0, w, h, self.grad([(0, "#1a1f27"), (0.5, "#3a332c"), (1, "#1c1a1b")]))
        for i in range(n + 1):
            x = w * i / n
            self.rect(x - 13, h * 0.08, 26, h * base, self.grad([(0, "#6b5d49"), (0.5, "#4a4136"), (1, "#2a2723")], vertical=False))
            self.rect(x - 18, h * 0.07, 36, 9, "#7a6a50")
            if i < n:
                xc = x + w / n / 2
                aw = w / n * 0.27
                self.path(f"M{xc-aw} {h*base}V{h*.27}a{aw} {aw} 0 0 1 {2*aw} 0V{h*base}Z", self.grad([(0, "#2c3a49"), (1, "#191e26")]))
                self.glow(xc, h * 0.2, 60, BRASS, 0.3)

    def console(self, x, y, w, s, col):
        self.path(f"M{x} {y}L{x+16*s} {y-28*s}H{x+w-16*s}L{x+w} {y}V{y+46*s}H{x}Z", self.grad([(0, mix(NIGHT, STEEL, 0.22)), (1, VOID)]))
        n = max(2, int(w // (58 * s)))
        for i in range(n):
            q = x + 16 * s + i * (w - 32 * s) / n
            self.rect(q + 4, y - 62 * s, (w - 32 * s) / n - 8, 32 * s, mix(col, VOID, 0.62), f'rx="3" stroke="{col}" stroke-width="1.4"')
            for k in range(3):
                self.line(q + 10, y - (54 - k * 8) * s, q + 10 + self.rng.uniform(10, (w - 32 * s) / n - 26), y - (54 - k * 8) * s, col, 2, 'opacity=".7"')

    def bigmap(self, x, y, w, h, col=STEEL, marks=True):
        self.n += 1
        cid = f"m{self.n}"
        self.defs.append(f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6"/></clipPath>')
        self.rect(x - 5, y - 5, w + 10, h + 10, VOID, f'rx="9" stroke="{mix(col, VOID, .3)}" stroke-width="2"')
        self.add(f'<g clip-path="url(#{cid})">')
        self.rect(x, y, w, h, self.grad([(0, "#1a2c3a"), (1, "#101a23")]))
        for i in range(1, 12):
            self.line(x + w * i / 12, y, x + w * i / 12, y + h, col, 0.8, 'opacity=".22"')
        for i in range(1, 6):
            self.line(x, y + h * i / 6, x + w, y + h * i / 6, col, 0.8, 'opacity=".22"')
        spots = [(0.16, 0.42, 0.1, 0.24), (0.42, 0.62, 0.12, 0.2), (0.66, 0.32, 0.13, 0.17), (0.88, 0.66, 0.07, 0.2), (0.36, 0.17, 0.05, 0.08), (0.62, 0.86, 0.05, 0.07)]
        for a, b, c, e in spots:
            self.land(x + w * a, y + h * b, w * c, h * e, mix(col, VOID, 0.55), mix(col, CREAM, 0.25))
        if marks:
            pts = [(x + w * a, y + h * b) for a, b, *_ in spots[:4]]
            for (a, b), (c, e) in zip(pts, pts[1:]):
                self.path(f"M{a:.0f} {b:.0f}Q{(a+c)/2:.0f} {min(b, e)-h*.24:.0f} {c:.0f} {e:.0f}", "none", f'stroke="{BRASS}" stroke-width="2" stroke-dasharray="7 5"')
            for i, (a, b) in enumerate(pts):
                self.glow(a, b, 20, [RED, BRASS, BRASS, GREEN][i], 0.8)
                self.add(f'<circle cx="{a:.0f}" cy="{b:.0f}" r="4" fill="{CREAM}"/>')
        self.add("</g>")

    def crowd(self, y, n, s, col, rim=None, signs=False):
        for i in range(n):
            x = (i + self.rng.uniform(0.1, 0.9)) * self.w / n
            q = s * self.rng.uniform(0.85, 1.15)
            yy = y + self.rng.uniform(-6, 8)
            if signs and self.rng.random() < 0.28:
                c = self.rng.choice([STEEL, VIOLET, BRASS, GREEN])
                self.line(x + 20 * q, yy + 20 * q, x + 20 * q, yy - 34 * q, mix(BRASS, VOID, 0.5), 3 * q)
                self.rect(x + 2 * q, yy - 60 * q, 36 * q, 26 * q, mix(c, VOID, 0.25), 'rx="3"')
            self.person(x, yy, q, col, rim)

    def podium(self, x, y, s, col=NIGHT):
        self.path(f"M{x-34*s} {y-62*s}H{x+34*s}L{x+26*s} {y}H{x-26*s}Z", self.grad([(0, mix(col, BRASS, 0.3)), (1, col)]))
        self.rect(x - 38 * s, y - 68 * s, 76 * s, 8 * s, BRASS)
        self.path(f"M{x} {y-46*s}l{9*s} {9*s}l{-9*s} {9*s}l{-9*s} {-9*s}Z", BRASS)
        self.path(f"M{x-10*s} {y-68*s}q{2*s} {-14*s} {8*s} {-18*s}M{x+10*s} {y-68*s}q{-2*s} {-14*s} {-8*s} {-18*s}", "none", f'stroke="{STEEL}" stroke-width="{2*s}"')

    def servers(self, cx, cy, col):
        """One-point-perspective corridor of anonymous racks."""
        w, h = self.w, self.h
        self.rect(0, 0, w, h, "#0e141b")
        n = 9
        for s in (-1, 1):
            edge = cx if s < 0 else w - cx
            for i in range(n):
                a, b = 0.07 * 1.36**i, 0.07 * 1.36 ** (i + 1) * 0.965
                x0, x1 = cx + s * edge * a * 1.15, cx + s * edge * b * 1.15
                t0, t1 = cy - (cy + 30) * a, cy - (cy + 30) * b
                b0, b1 = cy + (h - cy + 46) * a, cy + (h - cy + 46) * b
                self.path(f"M{x0:.1f} {t0:.1f}L{x1:.1f} {t1:.1f}V{b1:.1f}L{x0:.1f} {b0:.1f}Z", mix("#1b2530", STEEL, 0.05 + i * 0.012), f'stroke="{VOID}" stroke-width="1.5"')
                for k in range(1, 15):
                    q = k / 15
                    ya, yb = t0 + (b0 - t0) * q, t1 + (b1 - t1) * q
                    c = self.rng.choice([col, col, GREEN, BRASS])
                    f0, f1 = self.rng.uniform(0.1, 0.3), self.rng.uniform(0.45, 0.92)
                    self.line(x0 + (x1 - x0) * f0, ya + (yb - ya) * f0, x0 + (x1 - x0) * f1, ya + (yb - ya) * f1, c, 0.8 + a * 2.6, f'opacity="{self.rng.uniform(.3, .95):.2f}"')
        for i in range(8):
            a = 0.08 * 1.42**i
            y = cy + (h - cy + 40) * a
            self.line(cx - cx * a, y, cx + (w - cx) * a, y, col, 1.2, 'opacity=".28"')
            y = cy - (cy + 30) * a
            self.line(cx - 90 * a * 2, y, cx + 90 * a * 2, y, CREAM, 2 + 5 * a, 'opacity=".5"')
        self.glow(cx, cy, 150, col, 0.75)

    def lightning(self, x, y, h):
        d, yy = f"M{x} {y}", y
        while yy < y + h:
            x += self.rng.uniform(-22, 18)
            yy += h / 7
            d += f"L{x:.0f} {yy:.0f}"
        self.path(d, "none", f'stroke="{STEEL}" stroke-width="12" opacity=".45" filter="url(#b4)"')
        self.path(d, "none", f'stroke="{CREAM}" stroke-width="2.6"')

    def svg(self):
        w, h = self.w, self.h
        vig = self.grad([(0.55, VOID, 0), (1, VOID, 0.72)], radial=(w / 2, h * 0.46, w * 0.62))
        filt = "".join(f'<filter id="b{k}" x="-60%" y="-300%" width="220%" height="700%"><feGaussianBlur stdDeviation="{k}"/></filter>' for k in (4, 9))
        s = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{filt}{"".join(self.defs)}</defs>'
             f'{"".join(self.body)}<rect width="{w}" height="{h}" fill="{vig}"/><rect width="{w}" height="{h}" fill="{BRASS}" opacity=".03"/></svg>')
        s = re.sub(r'id="(\w+)"', rf'id="{self.name}-\1"', s)
        return re.sub(r"url\(#(\w+)\)", rf"url(#{self.name}-\1)", s)


# --- scenes -----------------------------------------------------------------


def start_banner(s):
    s.rect(0, 0, s.w, s.h, s.grad([(0, "#10161d"), (1, "#1b2530")]))
    s.bigmap(250, 34, 580, 200)
    for x, c in ((36, BRASS), (858, GREEN)):
        s.rect(x, 50, 186, 168, "#111a22", f'rx="6" stroke="{mix(c, VOID, .4)}" stroke-width="2"')
        s.chart(x + 14, 76, 158, 118, c, 14)
    s.glow(540, 150, 420, STEEL, 0.2)
    for x in (30, 290, 550, 810):
        s.console(x, 300, 240, 0.9, STEEL)
    for x in (150, 410, 540, 670, 930):
        s.person(x, 262, 1.25, "#0c1116", STEEL)


def government_banner(s):
    s.hall(7, 0.6)
    for i in range(7):
        s.glow(s.w * (i + 0.5) / 7, 130, 80, STEEL, 0.25)
    for i, x in enumerate((60, 214, 830, 984)):
        s.flag(x, 226, 130, i, 1.1)
    for i in range(9):
        s.person(228 + i * 78, 190, 1.0, "#141a21", BRASS)
    s.path("M150 246Q540 190 930 246L1010 296Q540 380 70 296Z", s.grad([(0, "#7a5a3a"), (1, "#3a2a1f")]))
    s.path("M150 246Q540 190 930 246", "none", f'stroke="{BRASS}" stroke-width="3" opacity=".7"')
    for i in range(9):
        x = 236 + i * 76
        s.path(f"M{x} {250-abs(i-4)*-2}l26 -3l5 11l-28 3Z", CREAM, 'opacity=".75"')
    for i in range(6):
        s.person(140 + i * 160, 312, 1.7, "#0d1217", BRASS)


def economy_banner(s):
    s.sky("#1a2533", "#4a4a5a", "#c08a55", 0.78)
    s.glow(760, 250, 330, AMBER, 0.6)
    s.clouds(90, 50, CREAM, 10, 0.12)
    s.skyline(284, 60, 130, "#3a4252", None, 24, 50)
    s.skyline(290, 70, 215, "#1c2530", [AMBER, CREAM, BRASS], 34, 66)
    s.sea(286, "#2c3440", VOID, 760, 120)
    s.chart(470, 70, 560, 170, BRASS, 26, 1.0, False)


def energy_banner(s):
    s.sky("#1c2a38", "#54606a", "#d09a5c", 0.8)
    s.glow(300, 230, 280, AMBER, 0.7)
    s.clouds(80, 40, CREAM, 9, 0.13)
    s.hills(232, 14, "#3c4a50")
    for x, h, t in ((90, 110, 10), (210, 130, 50), (345, 100, 85), (470, 122, 20)):
        s.turbine(x, 246, h, "#cfd2cd", t)
    s.cooling(760, 262, 140, "#4d5a66")
    s.cooling(890, 268, 158, "#45525e")
    s.rect(630, 232, 90, 34, "#2a343e")
    for i in range(6):
        s.rect(638 + i * 13, 242, 7, 7, AMBER)
    s.hills(276, 9, "#222e35")
    for i, x in enumerate((560, 1020)):
        s.pylon(x, 300, 190 - i * 30, "#10161c")
    for q in (0.72, 0.88):
        s.path(f"M590 {300-190*q}Q800 {330-170*q} 995 {300-160*q}M0 {330-190*q}Q300 {360-170*q} 530 {300-190*q}", "none", f'stroke="{VOID}" stroke-width="1.6"')
    for i in range(12):
        x = i * 92 - 20
        s.path(f"M{x} 340L{x+18} 302H{x+80}L{x+70} 340Z", s.grad([(0, mix(STEEL, "#1b3550", 0.4)), (1, "#16263a")]), f'stroke="{STEEL}" stroke-width="1"')


def pol_banner(s):
    s.hall(9, 0.5)
    s.hemicycle(540, 318, 120, 560, 9, 0.36)
    s.rect(470, 262, 140, 40, s.grad([(0, "#6d5033"), (1, "#33261b")]))
    s.rect(462, 256, 156, 8, BRASS)
    s.podium(540, 322, 0.95, "#3a2a1f")
    for i, x in enumerate((424, 634)):
        s.flag(x, 300, 92, i + 2, 0.8)


def round_table(s, cx, cy, rx, n, scale, flags=True):
    if flags:
        for i in range(n):
            s.flag(cx - rx * 0.92 + i * rx * 1.84 / (n - 1), cy - rx * 0.13, 96 * scale, i, 0.78 * scale)
    for i in range(n):
        a = math.pi * (i + 0.5) / n
        s.person(cx - rx * 1.0 * math.cos(a), cy - rx * 0.27 * math.sin(a) - 6 * scale, 0.95 * scale, "#161c24", BRASS)
    s.add(f'<ellipse cx="{cx}" cy="{cy+16*scale}" rx="{rx}" ry="{rx*.23:.0f}" fill="#241b15"/><ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{rx*.23:.0f}" fill="{s.grad([(0, "#8a6743"), (1, "#4a3525")])}"/><ellipse cx="{cx}" cy="{cy}" rx="{rx*.6:.0f}" ry="{rx*.125:.0f}" fill="#1d2732" stroke="{BRASS}" stroke-width="2"/>')
    s.path(f"M{cx} {cy-rx*.075}l{rx*.07} {rx*.075}l{-rx*.07} {rx*.075}l{-rx*.07} {-rx*.075}Z", BRASS, 'opacity=".8"')


def world_banner(s):
    s.rect(0, 0, s.w, s.h, s.grad([(0, "#141b23"), (1, "#26303a")]))
    s.bigmap(300, 26, 480, 128, STEEL)
    for i in range(6):
        s.rect(20 + i * 42, 30, 14, 190, "#202a34")
        s.rect(828 + i * 42, 30, 14, 190, "#202a34")
    s.glow(540, 180, 400, BRASS, 0.2)
    round_table(s, 540, 252, 350, 11, 1.05)


def war_banner(s):
    s.sky("#18222d", "#46505c", "#b98a5c", 0.62)
    s.glow(820, 215, 300, AMBER, 0.65)
    s.clouds(70, 45, "#0f151c", 12, 0.35)
    s.sea(222, "#4a5058", "#121a22", 820, 170)
    s.warship(170, 236, 0.5, "#28323d")
    s.warship(950, 240, 0.55, "#28323d")
    s.carrier(560, 272, 0.98, "#1c252f")
    for x, y, q in ((250, 84, 0.95), (330, 112, 0.8), (190, 122, 0.8)):
        s.jet(x, y, q, "#0e141a")


def intel_banner(s):
    s.sky("#0f151d", "#1d2b3a", "#3f5566", 0.8)
    s.stars(150, 200)
    s.glow(700, 250, 360, GREEN, 0.2)
    for r in (90, 150, 210, 270):
        s.add(f'<circle cx="700" cy="214" r="{r}" fill="none" stroke="{GREEN}" stroke-width="1.3" opacity="{.5-r/700:.2f}"/>')
    s.path("M700 214L955 128A270 270 0 0 0 890 24Z", GREEN, 'opacity=".12"')
    s.hills(262, 12, "#1a242d")
    for x, r in ((330, 34), (430, 50), (560, 40), (860, 36), (960, 52)):
        s.radome(x, 284, r)
    s.dish(700, 290, 1.5)
    s.dish(210, 290, 1.0, -1)
    s.rect(610, 262, 46, 26, NIGHT)
    for i in range(3):
        s.rect(617 + i * 12, 270, 7, 6, AMBER)
    s.hills(304, 6, "#10171e")


def role_government(s):
    s.hall(5, 0.66)
    s.rect(190, 60, 340, 180, "#0f151c", f'rx="4" stroke="{BRASS}" stroke-width="5"')
    s.rect(196, 66, 328, 168, s.grad([(0, "#26394c"), (1, "#b98a5c")]))
    s.skyline(234, 24, 92, "#1d2732", [AMBER, CREAM], 20, 40, 196, 490)
    s.line(360, 62, 360, 238, BRASS, 5)
    s.flag(140, 300, 210, 0, 1.7)
    s.flag(548, 300, 210, 0, 1.7)
    s.person(360, 210, 2.1, "#10161d", BRASS)
    s.path("M130 296H590L640 405H80Z", s.grad([(0, "#7a5636"), (1, "#2b1f17")]))
    s.rect(122, 288, 476, 11, "#9a7446")
    s.path("M300 288l8 -30h104l8 30Z", "#d8d2c2")
    s.path("M210 288v-34q0 -12 20 -12t20 12v34Z", mix(GREEN, VOID, 0.4))
    s.path("M360 326l22 22l-22 22l-22 -22Z", BRASS)


def role_opposition(s):
    s.hall(6, 0.5)
    s.glow(360, 90, 280, BRASS, 0.35)
    s.hemicycle(360, 300, 110, 420, 7, 0.4)
    s.path("M360 -20L200 330H520Z", CREAM, 'opacity=".06"')
    s.person(360, 196, 2.3, "#0f151c", BRASS)
    s.podium(360, 372, 1.9, "#4a2a2c")
    s.crowd(392, 13, 1.35, "#0b1015", STEEL)


def scenario_sandbox(s):
    s.rect(0, 0, s.w, s.h, "#0c1118")
    s.stars(190, s.h)
    s.glow(360, 470, 520, STEEL, 0.5)
    s.n += 1
    cid = f"m{s.n}"
    s.defs.append(f'<clipPath id="{cid}"><circle cx="360" cy="560" r="470"/></clipPath>')
    s.add(f'<circle cx="360" cy="560" r="470" fill="{s.grad([(0, "#33536c"), (.75, "#1a2c3c"), (1, "#7d9cb5")], radial=(300, 330, 640))}"/><g clip-path="url(#{cid})">')
    lands = [(170, 260, 105, 60), (395, 205, 120, 48), (590, 300, 95, 70), (330, 350, 85, 40), (90, 385, 70, 30)]
    for a, b, c, d in lands:
        s.land(a, b, c, d, "#3c5148", mix(GREEN, CREAM, 0.2))
        for _ in range(26):
            x, y = s.rng.gauss(a, c * 0.42), s.rng.gauss(b, d * 0.4)
            s.glow(round(x), round(y), s.rng.randint(4, 10), AMBER, 0.9)
    s.path("M170 260Q290 120 395 205T590 300M330 350Q470 250 590 300", "none", f'stroke="{BRASS}" stroke-width="2" stroke-dasharray="6 6"')
    s.add("</g>", f'<circle cx="360" cy="560" r="471" fill="none" stroke="{mix(STEEL, CREAM, .4)}" stroke-width="3" opacity=".7"/>')
    s.glow(660, 70, 110, BRASS, 0.7)


def scenario_energy(s):
    s.sky("#241c20", "#74433a", "#d6995a", 0.66)
    s.glow(200, 250, 250, AMBER, 0.75)
    s.clouds(80, 60, "#140f12", 14, 0.45)
    s.sea(262, "#6a4a40", "#15161b", 200, 150)
    s.rig(560, 276, 1.25, "#1a1b20")
    s.rig(330, 266, 0.55, "#2c2628")
    s.tanker(210, 318, 0.95, "#22242a")


def scenario_ai(s):
    s.servers(360, 190, STEEL)
    for r in (34, 52, 72):
        s.add(f'<circle cx="360" cy="190" r="{r}" fill="none" stroke="{BRASS if r != 52 else STEEL}" stroke-width="2.4" stroke-dasharray="{r*.9:.0f} {r*.35:.0f}" opacity=".9"/>')
    s.path("M360 162l24 14v28l-24 14l-24 -14v-28Z", mix(BRASS, VOID, 0.35), f'stroke="{CREAM}" stroke-width="2.4"')
    s.person(360, 322, 1.3, "#090d12", STEEL)


def scenario_debt(s):
    s.sky("#1a2029", "#3d3f4a", "#86604d", 0.85)
    s.clouds(70, 50, "#0f1318", 14, 0.45)
    s.skyline(330, 60, 150, "#242b35", None, 30, 60)
    s.temple(360, 356, 370, 150, "#6a655c", 8)
    s.rect(0, 354, s.w, 60, "#171b21")
    s.chart(60, 60, 600, 230, RED, 24, -1.15, False)


def scenario_storm(s):
    s.sky("#0d1218", "#26333f", "#566570", 0.66)
    for i in range(7):
        r = 40 + i * 34
        s.path(f"M{430-r} 92A{r} {r*.3:.0f} 0 1 1 {430+r*.7:.0f} {92+r*.2:.0f}", "none", f'stroke="{mix(STEEL, CREAM, .2)}" stroke-width="{15+i*3}" opacity=".13" filter="url(#b4)" stroke-linecap="round"')
    s.clouds(60, 60, "#090d12", 16, 0.5)
    s.lightning(150, 40, 220)
    s.lightning(610, 60, 200)
    s.sea(264, "#34424d", "#0f151b", None, 150)
    s.warship(370, 306, 1.15, "#1a232c")
    for i in range(7):
        x = i * 120 - 50
        s.path(f"M{x} 420C{x+20} 350 {x+60} 338 {x+86} 356C{x+66} 356 {x+70} 376 {x+110} 384L{x+150} 420Z", mix("#22303a", STEEL, 0.12 + 0.03 * (i % 3)))
        s.path(f"M{x+10} 382C{x+30} 348 {x+62} 340 {x+86} 356", "none", f'stroke="{CREAM}" stroke-width="3" opacity=".5"')


# Thumbnails are drawn at 640x360 and reduced to 160x90: bold shapes only.
def pol_rally(s):
    s.sky("#141b26", "#2d3346", "#6a4a4a")
    s.skyline(236, 50, 130, "#1c232e", [AMBER], 40, 70)
    for x in (150, 320, 490):
        s.path(f"M{x} 0L{x-70} 250H{x+70}Z", BRASS, 'opacity=".16"')
    s.rect(120, 214, 400, 40, mix(RED, VOID, 0.45))
    s.person(320, 120, 1.9, "#0f141a", CREAM)
    s.podium(320, 224, 1.3)
    s.flag(180, 222, 130, 1, 1.6)
    s.flag(430, 222, 130, 1, 1.6)
    s.crowd(292, 13, 1.7, "#0a0e13", BRASS, True)


def pol_tv(s):
    s.rect(0, 0, 640, 360, s.grad([(0, "#141d2b"), (1, "#26384c")]))
    s.bigmap(170, 40, 300, 130, STEEL, False)
    for x in (60, 580):
        s.path(f"M{x} 0L{x-90} 300H{x+90}Z", STEEL, 'opacity=".22"')
    s.add(f'<ellipse cx="320" cy="300" rx="300" ry="46" fill="#1a2634" stroke="{BRASS}" stroke-width="4"/>')
    for x in (200, 440):
        s.person(x, 150, 1.9, "#0d1218", CREAM)
        s.podium(x, 292, 1.5)
    s.path("M286 360V300H354V360Z M270 262H370V306H270Z M370 274l30 -14v48l-30 -14Z", "#080b0f")


def pol_social(s):
    s.rect(0, 0, 640, 360, s.grad([(0, "#1b2130"), (1, "#141a22")]))
    s.glow(320, 180, 300, VIOLET, 0.4)
    for x, y, c, r in ((150, 60, STEEL, -8), (430, 60, VIOLET, 8), (280, 34, BRASS, 0)):
        s.add(f'<g transform="rotate({r} {x+40} 180)">')
        s.rect(x, y, 120 if r else 130, 240 if r else 290, "#0d1218", f'rx="18" stroke="{c}" stroke-width="6"')
        s.rect(x + 14, y + 24, 92 if r else 102, 90, mix(c, VOID, 0.35), 'rx="6"')
        for k in range(3):
            s.rect(x + 14, y + 128 + k * 24, (92 if r else 102) * (1 - k * 0.2), 10, mix(c, CREAM, 0.3), 'rx="5"')
        s.add("</g>")
    for x, y, c in ((90, 90, RED), (560, 130, GREEN), (110, 280, BRASS)):
        s.path(f"M{x} {y+22}c-44 -30 -22 -58 0 -38c22 -20 44 8 0 38Z", c)


def pol_parliament(s):
    s.hall(5, 0.5)
    s.hemicycle(320, 316, 90, 350, 6, 0.46)
    s.podium(320, 342, 1.5, "#3a2a1f")


def news_war(s):
    s.sky("#2a2226", "#7a4a3c", "#cf8f55", 0.8)
    s.glow(470, 220, 220, AMBER, 0.7)
    s.clouds(80, 50, "#140f12", 10, 0.5)
    s.hills(276, 12, "#1c1a1c")
    c = "#0f1216"
    s.path("M150 296L176 244H452L486 270L470 296Z M226 244L252 200H372L396 244Z M388 212L566 196V206L392 226Z", c)
    s.rect(144, 280, 344, 44, c, 'rx="22"')
    for i in range(6):
        s.add(f'<circle cx="{176+i*56}" cy="302" r="16" fill="#2b2a2b" stroke="{BRASS}" stroke-width="2.4"/>')
    s.path("M240 208L254 200H372", "none", f'stroke="{AMBER}" stroke-width="4"')
    s.jet(170, 80, 2.2, c)


def news_intel(s):
    s.sky("#0f151d", "#1d2b3a", "#3f5566")
    s.stars(70, 200)
    for r in (70, 120, 170):
        s.add(f'<circle cx="400" cy="150" r="{r}" fill="none" stroke="{GREEN}" stroke-width="3" opacity=".45"/>')
    s.path("M400 150L560 92A170 170 0 0 0 500 13Z", GREEN, 'opacity=".25"')
    s.hills(292, 8, "#121920")
    s.radome(170, 306, 72)
    s.dish(410, 312, 2.8)


def news_economy(s):
    s.sky("#1a2533", "#4a4a5a", "#c08a55", 0.9)
    s.skyline(330, 90, 230, "#1c2530", [AMBER, CREAM], 60, 100)
    s.rect(0, 326, 640, 40, VOID)
    s.chart(60, 50, 520, 230, GREEN, 12, 1.0, False)


def news_politics(s):
    s.sky("#202c3a", "#56606c", "#c79762", 0.9)
    s.temple(320, 330, 420, 150, "#77705f", 6)
    s.rect(0, 328, 640, 40, "#1a2027")
    s.flag(56, 330, 190, 2, 2.0)


def news_energy(s):
    s.sky("#1c2a38", "#5a666e", "#d6a05e", 0.9)
    s.glow(180, 210, 220, AMBER, 0.7)
    s.hills(290, 12, "#2a363c")
    s.turbine(130, 312, 200, "#d8d9d2", 18)
    s.turbine(270, 306, 150, "#c2c7c4", 60)
    s.cooling(460, 310, 190, "#4a5763")
    s.hills(322, 6, "#141b21")


def news_diplomacy(s):
    s.rect(0, 0, 640, 360, s.grad([(0, "#1a232d"), (1, "#2c3640")]))
    s.glow(320, 120, 300, BRASS, 0.35)
    round_table(s, 320, 254, 250, 5, 1.75)


def news_ai(s):
    s.servers(320, 170, STEEL)
    s.rect(230, 80, 180, 180, "#101820", f'rx="16" stroke="{BRASS}" stroke-width="7"')
    s.rect(270, 120, 100, 100, mix(STEEL, VOID, 0.35), f'rx="8" stroke="{CREAM}" stroke-width="4"')
    for i in range(5):
        q = 98 + i * 34
        for x1, x2 in ((190, 230), (410, 450)):
            s.line(x1, q + 4, x2, q + 4, BRASS, 7)
        s.line(250 + i * 34, 40, 250 + i * 34, 80, BRASS, 7)
        s.line(250 + i * 34, 260, 250 + i * 34, 300, BRASS, 7)


BANNERS = (start_banner, government_banner, economy_banner, energy_banner, pol_banner, world_banner, war_banner, intel_banner)
CARDS = (role_government, role_opposition, scenario_sandbox, scenario_energy, scenario_ai, scenario_debt, scenario_storm)
THUMBS = (pol_rally, pol_tv, pol_social, pol_parliament, news_war, news_intel, news_economy, news_politics, news_energy, news_diplomacy, news_ai)


def draw(funcs, w, h):
    items = []
    for fn in funcs:
        scene = Scene(fn.__name__, w, h)
        fn(scene)
        items.append((fn.__name__, scene.svg()))
    return render(items, w, h, cols=2, per_page=6)


def main():
    preview = Path(sys.argv[1]) if len(sys.argv) > 1 else None
    hd = preview or ASSETS / "art_hd"
    raw = preview or ASSETS / "art_rgba"
    hd.mkdir(parents=True, exist_ok=True)
    for name, image in (draw(BANNERS, 1080, 360) | draw(CARDS, 720, 405)).items():
        image.convert("RGB").save(hd / f"{name}.png", optimize=True)
    for name, image in draw(THUMBS, 640, 360).items():
        small = image.convert("RGB").resize((160, 90), Image.LANCZOS)
        if preview:
            small.save(raw / f"{name}.png")
        else:
            (raw / f"{name}.rgba").write_bytes(small.convert("RGBA").tobytes())
    print(f"{len(BANNERS)} banners, {len(CARDS)} cards, {len(THUMBS)} thumbnails")


if __name__ == "__main__":
    main()
