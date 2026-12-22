import React, { useId, useMemo, useState } from 'react';
import { Politician, PortraitSpec } from '../engine/types';
import { resolvePoliticianPortraitUrl } from '../data/portraitRegistry';
import { FlagBadge } from './FlagBadge';

export interface PoliticianPortraitProps {
  politician: Politician;
  iso2?: string;
  size?: number; // px square/portrait box, default 56
  showFlagBadge?: boolean;
  rounded?: number;
}

/* ============================================================================
   Deterministic Color & Painterly Shading Utilities
   ============================================================================ */

interface RGB {
  r: number;
  g: number;
  b: number;
}

function parseHex(hex: string | undefined, fallback: RGB): RGB {
  if (!hex || typeof hex !== 'string') return fallback;
  const clean = hex.trim().replace(/^#/, '');
  if (clean.length === 3) {
    const r = parseInt(clean[0] + clean[0], 16);
    const g = parseInt(clean[1] + clean[1], 16);
    const b = parseInt(clean[2] + clean[2], 16);
    if (!Number.isNaN(r) && !Number.isNaN(g) && !Number.isNaN(b)) {
      return { r, g, b };
    }
  }
  if (clean.length === 6) {
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    if (!Number.isNaN(r) && !Number.isNaN(g) && !Number.isNaN(b)) {
      return { r, g, b };
    }
  }
  return fallback;
}

function toHex({ r, g, b }: RGB): string {
  const c = (n: number) =>
    Math.max(0, Math.min(255, Math.round(n)))
      .toString(16)
      .padStart(2, '0');
  return `#${c(r)}${c(g)}${c(b)}`;
}

function mixRgb(a: RGB, b: RGB, t: number): RGB {
  const k = Math.max(0, Math.min(1, t));
  return {
    r: a.r + (b.r - a.r) * k,
    g: a.g + (b.g - a.g) * k,
    b: a.b + (b.b - a.b) * k,
  };
}

function mixHex(hexA: string, hexB: string, t: number, fallback = '#707b87'): string {
  const fb = parseHex(fallback, { r: 112, g: 123, b: 135 });
  const a = parseHex(hexA, fb);
  const b = parseHex(hexB, fb);
  return toHex(mixRgb(a, b, t));
}

function hashSeed(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

const DEFAULT_PORTRAIT: PortraitSpec = {
  skinTone: '#d9b194',
  hairColor: '#3a322c',
  hairStyle: 'short_part',
  suitColor: '#252d38',
  tieColor: '#7a2f32',
  bgTone: '#25313e',
  glasses: false,
  beard: 'none',
  ageLines: 1,
  uniform: false,
};

const IRIS_PALETTE = ['#3a4c5e', '#523b2c', '#3e4e3f', '#4b453a', '#2d3947', '#614633'];

/* ============================================================================
   Painterly SVG Institutional Portrait Renderer
   ============================================================================ */

interface PainterlySvgProps {
  politician: Politician;
  uid: string;
}

const PainterlyPortraitSvg: React.FC<PainterlySvgProps> = ({ politician, uid }) => {
  const spec: PortraitSpec = politician.portrait ?? DEFAULT_PORTRAIT;
  const isFemale = politician.gender === 'F';
  const isUniform = Boolean(spec.uniform);

  const seed = useMemo(
    () => hashSeed(`${politician.id}:${politician.firstName}:${politician.lastName}`),
    [politician.id, politician.firstName, politician.lastName]
  );

  // Subtle deterministic anatomical variations for individuality
  const faceWidthDelta = ((seed % 5) - 2) * 0.65; // -1.3..+1.3
  const browTilt = (((seed >> 3) % 5) - 2) * 0.25;
  const irisColor = IRIS_PALETTE[(seed >> 6) % IRIS_PALETTE.length];
  const hasScarf = isFemale && !isUniform && ((seed >> 9) % 2 === 0);
  const hasEarrings = isFemale && !isUniform && ((seed >> 11) % 3 !== 0);
  const glassesFrame =
    (seed >> 13) % 2 === 0 ? '#b79c68' : '#2d2622'; // Antique brass or dark tortoiseshell

  // Painterly color palette derived from PortraitSpec
  const bgLight = mixHex(spec.bgTone, '#928876', 0.26, '#394655');
  const bgMid = mixHex(spec.bgTone, '#1d242d', 0.14, '#25313e');
  const bgDeep = mixHex(spec.bgTone, '#0c1015', 0.64, '#11161d');

  // Skin uses warm ivory highlights & warm burnt-umber shadows (no muddy grey)
  const skinHighlight = mixHex(spec.skinTone, '#fff3e2', 0.34, '#eed3bd');
  const skinBase = spec.skinTone || '#d9b194';
  const skinMidShadow = mixHex(spec.skinTone, '#6b3e2e', 0.28, '#a67a62');
  const skinDeepShadow = mixHex(spec.skinTone, '#45241b', 0.52, '#7b503e');
  const skinRim = mixHex(spec.skinTone, '#f4ddb8', 0.44, '#e9c89f');
  const cheekTint = mixHex(spec.skinTone, '#b85449', 0.32, '#c57666');

  const lipUpper = mixHex(
    spec.skinTone,
    isFemale ? '#8b3c41' : '#7b433d',
    isFemale ? 0.52 : 0.38,
    '#9a5752'
  );
  const lipLower = mixHex(
    spec.skinTone,
    isFemale ? '#a84f53' : '#94574e',
    isFemale ? 0.44 : 0.3,
    '#b56d65'
  );

  // Hair shades (extra silver sheen when silver_classic)
  const isSilverStyle = spec.hairStyle === 'silver_classic';
  const hairMain = isSilverStyle
    ? mixHex(spec.hairColor, '#b9bec4', 0.55, '#a2a8af')
    : spec.hairColor || '#3a322c';
  const hairHighlight = mixHex(hairMain, '#ece7dc', isSilverStyle ? 0.48 : 0.28, '#6a625c');
  const hairDark = mixHex(hairMain, '#121010', 0.46, '#211c19');
  const browColor = mixHex(hairMain, '#1b1715', isSilverStyle ? 0.25 : 0.35, '#2b2522');

  // Suit & tie / uniform shades
  const suitBase = spec.suitColor || '#252d38';
  const suitLight = mixHex(suitBase, '#949aa0', 0.22, '#3a4350');
  const suitLapel = mixHex(suitBase, '#10141a', 0.24, '#1b222b');
  const suitDark = mixHex(suitBase, '#090c10', 0.52, '#12171e');

  const tieBase = spec.tieColor || '#7a2f32';
  const tieLight = mixHex(tieBase, '#ece3d0', 0.26, '#a55c5a');
  const tieDark = mixHex(tieBase, '#140c0c', 0.44, '#471a1c');

  // Anatomical coordinates (viewBox 0 0 120 124)
  const cx = 60;
  const fw = (isFemale ? 18.6 : 19.8) + faceWidthDelta; // Half-width at cheekbones
  const jw = (isFemale ? 13.6 : 16.0) + faceWidthDelta * 0.85; // Half-width at jaw
  const chinY = isFemale ? 77.6 : 78.8;
  const eyeY = 49.8;
  const leftEyeX = 49.8;
  const rightEyeX = 70.2;
  const neckHalfW = isFemale ? 8.0 : 9.7;

  // Sculpted head silhouette path
  const headPath = `
    M ${cx - fw} 45
    C ${cx - fw - 0.8} 30, ${cx - fw * 0.72} 19.5, ${cx} 19.2
    C ${cx + fw * 0.72} 19.5, ${cx + fw + 0.8} 30, ${cx + fw} 45
    C ${cx + fw - 0.3} 55.5, ${cx + jw + 1.5} 65.5, ${cx + jw * 0.84} 71.8
    C ${cx + jw * 0.56} 76.2, ${cx + 4.4} ${chinY}, ${cx} ${chinY}
    C ${cx - 4.4} ${chinY}, ${cx - jw * 0.56} 76.2, ${cx - jw * 0.84} 71.8
    C ${cx - jw - 1.5} 65.5, ${cx - fw + 0.3} 55.5, ${cx - fw} 45
    Z
  `;

  // Back hair layer (rendered behind neck & ears for longer/updo styles)
  const renderBackHair = () => {
    if (spec.hairStyle === 'wavy_bob') {
      return (
        <g>
          <path
            d={`
              M ${cx - fw - 5.5} 44
              C ${cx - fw - 7.5} 58, ${cx - fw - 7} 75, ${cx - fw - 1.5} 87
              C ${cx - fw + 6} 91, ${cx - 10} 89, ${cx} 86
              C ${cx + 10} 89, ${cx + fw - 6} 91, ${cx + fw + 1.5} 87
              C ${cx + fw + 7} 75, ${cx + fw + 7.5} 58, ${cx + fw + 5.5} 44
              C ${cx + fw + 3} 25, ${cx + 14} 14, ${cx} 14
              C ${cx - 14} 14, ${cx - fw - 3} 25, ${cx - fw - 5.5} 44
              Z
            `}
            fill={`url(#${uid}-hairBack)`}
          />
          {/* Soft internal wave folds on lower bob */}
          <path
            d={`M ${cx - fw - 4} 64 Q ${cx - fw - 1} 75, ${cx - fw + 3} 84`}
            fill="none"
            stroke={hairHighlight}
            strokeWidth="1.4"
            strokeOpacity="0.28"
            strokeLinecap="round"
          />
          <path
            d={`M ${cx + fw + 3.5} 65 Q ${cx + fw + 1} 75, ${cx + fw - 2} 84`}
            fill="none"
            stroke={hairDark}
            strokeWidth="1.6"
            strokeOpacity="0.45"
            strokeLinecap="round"
          />
        </g>
      );
    }

    if (spec.hairStyle === 'updo') {
      return (
        <g>
          {/* Classical institutional chignon / crown bun behind skull */}
          <ellipse cx={cx} cy={17.5} rx={12.5} ry={7.8} fill={`url(#${uid}-hairBack)`} />
          <path
            d={`M ${cx - 10} 16.5 Q ${cx} 12.2, ${cx + 10} 16.5`}
            fill="none"
            stroke={hairHighlight}
            strokeWidth="1.5"
            strokeOpacity="0.34"
            strokeLinecap="round"
          />
          {/* Subtle hair thickness behind upper ears */}
          <path
            d={`
              M ${cx - fw - 2.6} 44
              C ${cx - fw - 3} 28, ${cx - 13} 15.5, ${cx} 15.5
              C ${cx + 13} 15.5, ${cx + fw + 3} 28, ${cx + fw + 2.6} 44
              C ${cx + fw + 1} 54, ${cx + fw - 2} 60, ${cx + fw - 4} 63
              L ${cx - fw + 4} 63
              C ${cx - fw + 2} 60, ${cx - fw - 1} 54, ${cx - fw - 2.6} 44
              Z
            `}
            fill={`url(#${uid}-hairBack)`}
          />
        </g>
      );
    }

    if (isFemale && (spec.hairStyle === 'silver_classic' || spec.hairStyle === 'short_part')) {
      return (
        <path
          d={`
            M ${cx - fw - 4.2} 45
            C ${cx - fw - 5} 58, ${cx - fw - 2} 68, ${cx - fw + 3} 74
            L ${cx + fw - 3} 74
            C ${cx + fw + 2} 68, ${cx + fw + 5} 58, ${cx + fw + 4.2} 45
            C ${cx + fw + 2} 25, ${cx + 13} 15, ${cx} 15
            C ${cx - 13} 15, ${cx - fw - 2} 25, ${cx - fw - 4.2} 45
            Z
          `}
          fill={`url(#${uid}-hairBack)`}
        />
      );
    }

    return null;
  };

  // Front hair layer (all 7 HairStyle variants)
  const renderFrontHair = () => {
    switch (spec.hairStyle) {
      case 'short_part':
        return (
          <g>
            {/* Subtle forehead cast shadow beneath hairline */}
            <path
              d={`M ${cx - fw + 1} 36 Q ${cx - 4} 28.5, ${cx + fw - 1} 35`}
              fill="none"
              stroke={skinDeepShadow}
              strokeWidth="2.4"
              strokeOpacity="0.22"
              strokeLinecap="round"
            />
            <path
              d={`
                M ${cx - fw - 1.2} 48
                C ${cx - fw - 2.2} 36, ${cx - fw - 1.5} 23.5, ${cx - 12} 17.8
                C ${cx - 4} 14.2, ${cx + 8} 14.5, ${cx + 15.5} 18.8
                C ${cx + fw + 2.4} 23.5, ${cx + fw + 2.2} 36, ${cx + fw + 1.0} 48
                L ${cx + fw - 1.0} 46
                C ${cx + fw - 1.2} 39, ${cx + fw - 2.5} 32.5, ${cx + 12} 29.8
                C ${cx + 4} 28.0, ${cx - 5.5} 28.2, ${cx - 11.5} 26.2
                C ${cx - 14.5} 28.8, ${cx - fw + 1.6} 35, ${cx - fw + 1.0} 46
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            {/* Side-part definition & soft studio specular wave */}
            <path
              d={`M ${cx - 11.5} 26.2 Q ${cx - 9} 20.5, ${cx - 4.5} 18.5`}
              fill="none"
              stroke={hairDark}
              strokeWidth="1.2"
              strokeOpacity="0.6"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 8} 22.5 C ${cx - 1} 19.2, ${cx + 8.5} 20.2, ${cx + 14.5} 25`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="2.1"
              strokeOpacity="0.34"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 5} 25.5 C ${cx + 2} 23.8, ${cx + 10} 24.8, ${cx + 15.5} 28.2`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.2"
              strokeOpacity="0.22"
              strokeLinecap="round"
            />
          </g>
        );

      case 'slick_back':
        return (
          <g>
            <path
              d={`
                M ${cx - fw - 1.0} 47.5
                C ${cx - fw - 2.5} 34, ${cx - fw - 1} 21.5, ${cx - 10} 16.5
                C ${cx - 2} 13.5, ${cx + 6} 13.8, ${cx + 12.5} 17
                C ${cx + fw + 1.8} 21.8, ${cx + fw + 2.4} 34.5, ${cx + fw + 1.0} 47.5
                L ${cx + fw - 1.2} 45
                C ${cx + fw - 1.8} 37, ${cx + fw - 4.5} 29.5, ${cx + 9.5} 27.2
                C ${cx + 3} 25.8, ${cx - 3} 25.8, ${cx - 9.5} 27.2
                C ${cx - fw + 4.5} 29.5, ${cx - fw + 1.8} 37, ${cx - fw + 1.2} 45
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            {/* Brushed-back executive specular ridges */}
            <path
              d={`M ${cx - 12} 24.5 Q ${cx} 17.8, ${cx + 12} 24.2`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="2.2"
              strokeOpacity="0.38"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 8} 20.5 Q ${cx} 16.2, ${cx + 8} 20.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.3"
              strokeOpacity="0.26"
              strokeLinecap="round"
            />
            {/* Silver/light temple sweeps */}
            <path
              d={`M ${cx - fw - 0.5} 40 Q ${cx - fw + 0.5} 35, ${cx - fw + 2} 31`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.3"
              strokeOpacity="0.3"
              strokeLinecap="round"
            />
          </g>
        );

      case 'wavy_bob':
        return (
          <g>
            {/* Soft framing front sweep over temples */}
            <path
              d={`
                M ${cx - fw - 4.5} 56
                C ${cx - fw - 4} 39, ${cx - fw - 2} 22, ${cx - 10} 16.2
                C ${cx - 2} 13.5, ${cx + 8} 14.2, ${cx + 14.5} 18
                C ${cx + fw + 3} 23, ${cx + fw + 4.5} 39, ${cx + fw + 4.5} 56
                C ${cx + fw + 2} 50, ${cx + fw + 0.2} 41, ${cx + fw - 1.5} 34.5
                C ${cx + 12} 28.5, ${cx + 4.5} 27.5, ${cx - 4.5} 24.5
                C ${cx - 9.5} 28.2, ${cx - fw + 1.5} 34, ${cx - fw - 0.2} 44
                C ${cx - fw - 1.2} 50, ${cx - fw - 2.5} 54, ${cx - fw - 4.5} 56
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            {/* Specular silk hair sweep */}
            <path
              d={`M ${cx - 7} 21 C ${cx + 2} 18.2, ${cx + 12} 21, ${cx + fw + 0.5} 31`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="2.2"
              strokeOpacity="0.36"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 11} 24.5 C ${cx - fw + 2} 29, ${cx - fw - 2} 39, ${cx - fw - 3} 49`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.5"
              strokeOpacity="0.28"
              strokeLinecap="round"
            />
          </g>
        );

      case 'updo':
        return (
          <g>
            <path
              d={`
                M ${cx - fw - 1.2} 46
                C ${cx - fw - 2.4} 34, ${cx - fw - 1} 21, ${cx - 9} 16.8
                C ${cx - 2} 14.6, ${cx + 6} 14.8, ${cx + 12} 18
                C ${cx + fw + 1.6} 22, ${cx + fw + 2.2} 34, ${cx + fw + 1.2} 46
                L ${cx + fw - 1.2} 43.5
                C ${cx + fw - 1.6} 36, ${cx + 13} 28.5, ${cx + 5} 26.2
                C ${cx - 1} 24.5, ${cx - 7} 26.5, ${cx - 13} 29.8
                C ${cx - fw + 1.6} 35, ${cx - fw + 1.2} 40, ${cx - fw + 1.2} 43.5
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            <path
              d={`M ${cx - 9} 23.2 Q ${cx + 1} 18.8, ${cx + 12} 24.2`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.9"
              strokeOpacity="0.35"
              strokeLinecap="round"
            />
          </g>
        );

      case 'receding':
        return (
          <g>
            {/* Distinguished mature M-shaped hairline with clean crown and fuller sideburns */}
            <path
              d={`
                M ${cx - fw - 1.0} 48.5
                C ${cx - fw - 2.0} 38, ${cx - fw - 1.2} 27, ${cx - 13.5} 21.8
                C ${cx - 9.5} 18.8, ${cx - 4.5} 18.2, ${cx} 18.4
                C ${cx + 4.5} 18.2, ${cx + 9.5} 18.8, ${cx + 13.5} 21.8
                C ${cx + fw + 1.2} 27, ${cx + fw + 2.0} 38, ${cx + fw + 1.0} 48.5
                L ${cx + fw - 1.0} 46.5
                C ${cx + fw - 1.0} 40, ${cx + fw - 2.0} 35, ${cx + 14.5} 32.5
                C ${cx + 11.5} 28.5, ${cx + 7.5} 24.5, ${cx + 4.5} 23.2
                C ${cx + 1.8} 25.5, ${cx - 1.8} 25.5, ${cx - 4.5} 23.2
                C ${cx - 7.5} 24.5, ${cx - 11.5} 28.5, ${cx - 14.5} 32.5
                C ${cx - fw + 2.0} 35, ${cx - fw + 1.0} 40, ${cx - fw + 1.0} 46.5
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            {/* Soft temple sheen */}
            <path
              d={`M ${cx - fw - 0.2} 41 Q ${cx - fw + 0.8} 34, ${cx - 15} 28.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.5"
              strokeOpacity="0.32"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 4.5} 21.2 Q ${cx} 19.6, ${cx + 4.5} 21.2`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.4"
              strokeOpacity="0.26"
              strokeLinecap="round"
            />
          </g>
        );

      case 'cropped':
        return (
          <g>
            {/* Clean tactical close-cropped silhouette */}
            <path
              d={`
                M ${cx - fw - 0.6} 46.5
                C ${cx - fw - 1.4} 35, ${cx - fw - 0.6} 23.5, ${cx - 11.5} 18.5
                C ${cx - 4.5} 15.6, ${cx + 4.5} 15.6, ${cx + 11.5} 18.5
                C ${cx + fw + 0.6} 23.5, ${cx + fw + 1.4} 35, ${cx + fw + 0.6} 46.5
                L ${cx + fw - 1.0} 44.5
                C ${cx + fw - 1.2} 37.5, ${cx + 15} 31.5, ${cx + 11.5} 29.8
                C ${cx + 5} 27.6, ${cx - 5} 27.6, ${cx - 11.5} 29.8
                C ${cx - 15} 31.5, ${cx - fw + 1.2} 37.5, ${cx - fw + 1.0} 44.5
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            <path
              d={`M ${cx - 9} 22.5 Q ${cx - 1} 19.2, ${cx + 9} 22.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.8"
              strokeOpacity="0.26"
              strokeLinecap="round"
            />
          </g>
        );

      case 'silver_classic':
      default:
        return (
          <g>
            <path
              d={`
                M ${cx - fw - 1.8} 48.5
                C ${cx - fw - 3.2} 35.5, ${cx - fw - 2} 21.5, ${cx - 11.5} 16.5
                C ${cx - 3} 13.0, ${cx + 7.5} 13.5, ${cx + 14.5} 17.5
                C ${cx + fw + 2.8} 22.5, ${cx + fw + 3.0} 35.5, ${cx + fw + 1.8} 48.5
                L ${cx + fw - 1.0} 46
                C ${cx + fw - 1.4} 38, ${cx + 15} 31, ${cx + 11} 28.8
                C ${cx + 3.5} 26.8, ${cx - 4.5} 27.5, ${cx - 10.5} 25.2
                C ${cx - 15} 28.5, ${cx - fw + 1.5} 35, ${cx - fw + 1.0} 46
                Z
              `}
              fill={`url(#${uid}-hairMain)`}
            />
            {/* Distinguished brushed silver streaks */}
            <path
              d={`M ${cx - 10} 22.2 C ${cx - 1} 17.8, ${cx + 9} 18.8, ${cx + 16} 24.8`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="2.4"
              strokeOpacity="0.46"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - 6} 25.2 C ${cx + 2} 22.6, ${cx + 10.5} 23.6, ${cx + 16.5} 28.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.5"
              strokeOpacity="0.34"
              strokeLinecap="round"
            />
            <path
              d={`M ${cx - fw - 1.0} 41 Q ${cx - fw + 0.5} 34, ${cx - 14.5} 28.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.6"
              strokeOpacity="0.4"
              strokeLinecap="round"
            />
          </g>
        );
    }
  };

  // Facial hair renderer
  const renderFacialHair = () => {
    if (isFemale || spec.beard === 'none') return null;

    if (spec.beard === 'stubble') {
      return (
        <g clipPath={`url(#${uid}-faceClip)`}>
          <path
            d={`
              M ${cx - fw} 54
              C ${cx - 13} 59, ${cx - 9} 63, ${cx - 6} 64.5
              Q ${cx} 63.2, ${cx + 6} 64.5
              C ${cx + 9} 63, ${cx + 13} 59, ${cx + fw} 54
              L ${cx + fw + 2} 84
              L ${cx - fw - 2} 84
              Z
            `}
            fill={hairDark}
            fillOpacity="0.22"
          />
          {/* Slightly darker jawline stubble shadow */}
          <path
            d={`M ${cx - 14} 70 Q ${cx} 81, ${cx + 14} 70`}
            fill="none"
            stroke={hairDark}
            strokeWidth="4.5"
            strokeOpacity="0.14"
            strokeLinecap="round"
          />
        </g>
      );
    }

    if (spec.beard === 'trimmed') {
      return (
        <g>
          {/* Clipped sculpted beard contour */}
          <g clipPath={`url(#${uid}-faceClip)`}>
            <path
              d={`
                M ${cx - fw - 1} 49
                L ${cx - fw + 2.5} 52
                C ${cx - 14.5} 59.5, ${cx - 11} 64.2, ${cx - 7.5} 65.2
                Q ${cx} 63.4, ${cx + 7.5} 65.2
                C ${cx + 11} 64.2, ${cx + 14.5} 59.5, ${cx + fw - 2.5} 52
                L ${cx + fw + 1} 49
                L ${cx + fw + 2} 84
                L ${cx - fw - 2} 84
                Z
              `}
              fill={`url(#${uid}-beardGrad)`}
              fillOpacity="0.93"
            />
            {/* Soft chin highlight within beard */}
            <path
              d={`M ${cx - 7} 74.5 Q ${cx} 77.5, ${cx + 7} 74.5`}
              fill="none"
              stroke={hairHighlight}
              strokeWidth="1.5"
              strokeOpacity="0.24"
              strokeLinecap="round"
            />
          </g>
          {/* Mouth cutout skin glimpse under lower lip so mouth reads clearly */}
          <ellipse cx={cx} cy={69.5} rx={6.4} ry={2.6} fill={skinMidShadow} fillOpacity="0.65" />
        </g>
      );
    }

    return null;
  };

  // Mustache rendered over the upper lip for 'mustache' and 'trimmed'
  const renderMustache = () => {
    if (isFemale) return null;
    if (spec.beard !== 'mustache' && spec.beard !== 'trimmed') return null;

    return (
      <g>
        <path
          d={`
            M ${cx} 64.8
            C ${cx - 3.2} 64.5, ${cx - 6.8} 65.6, ${cx - 8.6} 67.8
            C ${cx - 6.2} 67.9, ${cx - 2.8} 67.1, ${cx} 66.8
            C ${cx + 2.8} 67.1, ${cx + 6.2} 67.9, ${cx + 8.6} 67.8
            C ${cx + 6.8} 65.6, ${cx + 3.2} 64.5, ${cx} 64.8
            Z
          `}
          fill={hairMain}
        />
        <path
          d={`M ${cx - 6.2} 66.4 Q ${cx - 2.8} 65.4, ${cx - 0.6} 65.7`}
          fill="none"
          stroke={hairHighlight}
          strokeWidth="0.9"
          strokeOpacity="0.32"
          strokeLinecap="round"
        />
      </g>
    );
  };

  // Clothing / Torso Layer
  const renderAttire = () => {
    const shoulderLeft = isFemale ? 16 : 11;
    const shoulderRight = isFemale ? 104 : 109;
    const shoulderY = isFemale ? 100 : 97;

    return (
      <g>
        {/* Main suit / blazer / military tunic silhouette */}
        <path
          d={`
            M ${shoulderLeft - 6} 126
            L ${shoulderLeft} ${shoulderY + 5}
            C ${shoulderLeft + 3} ${shoulderY - 4}, ${cx - 22} 89, ${cx - neckHalfW - 3} 86.5
            L ${cx + neckHalfW + 3} 86.5
            C ${cx + 22} 89, ${shoulderRight - 3} ${shoulderY - 4}, ${shoulderRight} ${shoulderY + 5}
            L ${shoulderRight + 6} 126
            Z
          `}
          fill={`url(#${uid}-suitGrad)`}
        />

        {/* Subtle shoulder-curve key highlight on viewer-left */}
        <path
          d={`M ${shoulderLeft + 2} ${shoulderY + 3} C ${shoulderLeft + 10} ${shoulderY - 5}, ${cx - 22} 89.5, ${cx - neckHalfW - 4} 87.2`}
          fill="none"
          stroke={suitLight}
          strokeWidth="1.6"
          strokeOpacity="0.42"
          strokeLinecap="round"
        />

        {isUniform ? (
          /* ================= MILITARY SERVICE UNIFORM ================= */
          <g>
            {/* High standing tunic collar */}
            <path
              d={`
                M ${cx - neckHalfW - 2.5} 86.2
                L ${cx - neckHalfW - 1.5} 92.8
                L ${cx} 95.8
                L ${cx + neckHalfW + 1.5} 92.8
                L ${cx + neckHalfW + 2.5} 86.2
                Q ${cx} 89.2, ${cx - neckHalfW - 2.5} 86.2
                Z
              `}
              fill={suitLapel}
              stroke="#c8ae74"
              strokeWidth="0.65"
              strokeOpacity="0.65"
            />
            {/* Gorget collar patches (antique brass / crimson accents) */}
            <polygon
              points={`${cx - neckHalfW - 0.5},88.5 ${cx - 3.5},90.2 ${cx - 4.2},93.4 ${cx - neckHalfW + 0.5},91.6`}
              fill={tieBase}
              stroke="#c8ae74"
              strokeWidth="0.55"
            />
            <polygon
              points={`${cx + neckHalfW + 0.5},88.5 ${cx + 3.5},90.2 ${cx + 4.2},93.4 ${cx + neckHalfW - 0.5},91.6`}
              fill={tieBase}
              stroke="#c8ae74"
              strokeWidth="0.55"
            />
            {/* Center uniform button placket */}
            <line
              x1={cx}
              y1={95.5}
              x2={cx}
              y2={125}
              stroke={suitDark}
              strokeWidth="1.4"
            />
            <line
              x1={cx + 1.1}
              y1={96}
              x2={cx + 1.1}
              y2={125}
              stroke={suitLight}
              strokeWidth="0.6"
              strokeOpacity="0.3"
            />
            {/* Brass uniform buttons */}
            {[103.5, 114.5].map((by) => (
              <g key={by}>
                <circle cx={cx} cy={by} r="2.2" fill="#8f7541" />
                <circle cx={cx - 0.3} cy={by - 0.3} r="1.6" fill="#d7be80" />
                <circle cx={cx - 0.7} cy={by - 0.8} r="0.55" fill="#fff5da" />
              </g>
            ))}

            {/* Left & Right Military Shoulder Epaulettes */}
            <g>
              <path
                d={`M ${shoulderLeft + 3} ${shoulderY + 2} L ${cx - 18} 88.2 L ${cx - 15.5} 92.8 L ${shoulderLeft + 6} ${shoulderY + 7.2} Z`}
                fill={suitLapel}
                stroke="#c8ae74"
                strokeWidth="1.05"
              />
              <circle cx={cx - 21.5} cy={91.5} r="1.35" fill="#e2ca8f" />
              <circle cx={cx - 29.5} cy={95.0} r="1.25" fill="#e2ca8f" />
              <circle cx={cx - 37} cy={98.2} r="1.25" fill="#e2ca8f" />
            </g>
            <g>
              <path
                d={`M ${shoulderRight - 3} ${shoulderY + 2} L ${cx + 18} 88.2 L ${cx + 15.5} 92.8 L ${shoulderRight - 6} ${shoulderY + 7.2} Z`}
                fill={suitLapel}
                stroke="#c8ae74"
                strokeWidth="1.05"
              />
              <circle cx={cx + 21.5} cy={91.5} r="1.35" fill="#e2ca8f" />
              <circle cx={cx + 29.5} cy={95.0} r="1.25" fill="#e2ca8f" />
              <circle cx={cx + 37} cy={98.2} r="1.25" fill="#e2ca8f" />
            </g>

            {/* Left-chest service medal ribbon bar (viewer right) */}
            <g transform="translate(72, 104)">
              <rect
                x="-0.8"
                y="-0.8"
                width="20.6"
                height="6.4"
                rx="0.8"
                fill="#11151b"
                stroke="#c8ae74"
                strokeWidth="0.55"
              />
              <rect x="0" y="0" width="4.75" height="4.8" fill="#9a4242" />
              <rect x="4.75" y="0" width="4.75" height="4.8" fill="#c8ae74" />
              <rect x="9.5" y="0" width="4.75" height="4.8" fill="#55758f" />
              <rect x="14.25" y="0" width="4.75" height="4.8" fill="#5b8463" />
              {/* Brass stripes across ribbons */}
              <line x1="2.3" y1="0" x2="2.3" y2="4.8" stroke="#ece7da" strokeWidth="0.7" strokeOpacity="0.6" />
              <line x1="11.8" y1="0" x2="11.8" y2="4.8" stroke="#c8ae74" strokeWidth="0.7" strokeOpacity="0.75" />
            </g>
            {/* Subtle service breast star below ribbon bar */}
            <circle cx={82} cy={115.5} r="2.8" fill="#b49a5d" stroke="#181c22" strokeWidth="0.6" />
            <circle cx={82} cy={115.5} r="1.2" fill="#efe2bc" />
          </g>
        ) : isFemale ? (
          /* ================= FEMALE FORMAL BLAZER & BLOUSE / SCARF ================= */
          <g>
            {/* Crisp institutional V-neck blouse */}
            <path
              d={`
                M ${cx - neckHalfW - 2.5} 86.2
                L ${cx} 113
                L ${cx + neckHalfW + 2.5} 86.2
                Z
              `}
              fill={`url(#${uid}-shirtGrad)`}
            />

            {hasScarf ? (
              /* Draped institutional silk scarf */
              <g>
                <path
                  d={`
                    M ${cx - neckHalfW - 3.5} 86.5
                    C ${cx - 8} 95, ${cx + 2} 97.5, ${cx + neckHalfW + 3} 86.5
                    L ${cx + neckHalfW + 5} 91
                    C ${cx + 7} 102.5, ${cx - 4} 103.5, ${cx - 10} 97
                    L ${cx - 7.5} 118
                    L ${cx - 1.5} 115
                    L ${cx - 3} 99.5
                    C ${cx - 9} 96, ${cx - neckHalfW - 4.5} 91, ${cx - neckHalfW - 3.5} 86.5
                    Z
                  `}
                  fill={`url(#${uid}-tieGrad)`}
                />
                <path
                  d={`M ${cx - 8} 92.5 Q ${cx + 1} 97, ${cx + 9.5} 91`}
                  fill="none"
                  stroke={tieLight}
                  strokeWidth="1.1"
                  strokeOpacity="0.45"
                  strokeLinecap="round"
                />
              </g>
            ) : (
              /* Subtle classic pearl / brass collar necklace */
              <g>
                <path
                  d={`M ${cx - 8.5} 90.2 Q ${cx} 96.4, ${cx + 8.5} 90.2`}
                  fill="none"
                  stroke="#dcd4c4"
                  strokeWidth="1.5"
                  strokeDasharray="1.8 1.5"
                  strokeLinecap="round"
                />
              </g>
            )}

            {/* Tailored blazer lapels */}
            <path
              d={`
                M ${cx - neckHalfW - 2.5} 86.2
                L ${cx - 18.5} 96.5
                L ${cx - 13.5} 100.2
                L ${cx - 16} 103.5
                L ${cx - 1} 125
                L ${cx - 0.5} 113
                Z
              `}
              fill={suitLapel}
            />
            <path
              d={`
                M ${cx + neckHalfW + 2.5} 86.2
                L ${cx + 18.5} 96.5
                L ${cx + 13.5} 100.2
                L ${cx + 16} 103.5
                L ${cx + 1} 125
                L ${cx + 0.5} 113
                Z
              `}
              fill={suitDark}
            />
            {/* Lapel edge highlight */}
            <path
              d={`M ${cx - neckHalfW - 2.5} 86.5 L ${cx - 17.8} 96.6 M ${cx - 15.5} 103.6 L ${cx - 1.5} 124`}
              fill="none"
              stroke={suitLight}
              strokeWidth="0.85"
              strokeOpacity="0.42"
            />
            {/* Institutional brass lapel pin */}
            <circle cx={cx + 13.2} cy={101.2} r="1.45" fill="#c8ae74" stroke="#181c22" strokeWidth="0.45" />
          </g>
        ) : (
          /* ================= MALE TAILORED SUIT, SHIRT & SILK TIE ================= */
          <g>
            {/* Dress shirt V-front */}
            <path
              d={`
                M ${cx - neckHalfW - 2.2} 86.2
                L ${cx} 118
                L ${cx + neckHalfW + 2.2} 86.2
                Z
              `}
              fill={`url(#${uid}-shirtGrad)`}
            />

            {/* Shirt collar wings */}
            <path
              d={`M ${cx - neckHalfW - 2} 86.2 L ${cx - 2.8} 93.2 L ${cx - 11.2} 96.2 L ${cx - neckHalfW - 3.2} 89.2 Z`}
              fill="#f1ece2"
              stroke="#c4bdb0"
              strokeWidth="0.45"
            />
            <path
              d={`M ${cx + neckHalfW + 2} 86.2 L ${cx + 2.8} 93.2 L ${cx + 11.2} 96.2 L ${cx + neckHalfW + 3.2} 89.2 Z`}
              fill="#ddd6c9"
              stroke="#b4ada0"
              strokeWidth="0.45"
            />

            {/* Silk tie cast shadow onto shirt */}
            <polygon
              points={`${cx + 1},95 ${cx + 6.4},120 ${cx + 1.5},120`}
              fill="#14181f"
              fillOpacity="0.16"
            />

            {/* Silk tie blade */}
            <path
              d={`
                M ${cx - 3.2} 95.5
                L ${cx + 3.2} 95.5
                L ${cx + 5.2} 124
                L ${cx - 5.2} 124
                Z
              `}
              fill={`url(#${uid}-tieGrad)`}
            />
            {/* Subtle diagonal woven silk stripes on tie */}
            <g stroke={tieLight} strokeOpacity="0.22" strokeWidth="0.85">
              <line x1={cx - 3.2} y1={103} x2={cx + 3.6} y2={99} />
              <line x1={cx - 3.8} y1={110} x2={cx + 4.1} y2={105.5} />
              <line x1={cx - 4.4} y1={117} x2={cx + 4.6} y2={112.5} />
            </g>
            {/* Tie dimple beneath knot */}
            <line
              x1={cx}
              y1={96.2}
              x2={cx}
              y2={101.2}
              stroke={tieDark}
              strokeWidth="1.2"
              strokeOpacity="0.55"
              strokeLinecap="round"
            />
            {/* Windsor tie knot */}
            <path
              d={`
                M ${cx - 4.2} 91.5
                L ${cx + 4.2} 91.5
                L ${cx + 3.1} 97.0
                L ${cx - 3.1} 97.0
                Z
              `}
              fill={tieBase}
              stroke={tieDark}
              strokeWidth="0.45"
            />
            <path
              d={`M ${cx - 3.0} 92.6 L ${cx + 0.5} 92.6`}
              stroke={tieLight}
              strokeWidth="1.0"
              strokeOpacity="0.48"
              strokeLinecap="round"
            />

            {/* Crisp notched suit lapels */}
            <path
              d={`
                M ${cx - neckHalfW - 2.2} 86.2
                L ${cx - 21.5} 97.5
                L ${cx - 15.2} 101.8
                L ${cx - 18.2} 105.5
                L ${cx - 1.5} 125
                L ${cx - 0.8} 116.5
                Z
              `}
              fill={suitLapel}
            />
            <path
              d={`
                M ${cx + neckHalfW + 2.2} 86.2
                L ${cx + 21.5} 97.5
                L ${cx + 15.2} 101.8
                L ${cx + 18.2} 105.5
                L ${cx + 1.5} 125
                L ${cx + 0.8} 116.5
                Z
              `}
              fill={suitDark}
            />
            {/* Left lapel crisp wool-satin highlight */}
            <path
              d={`M ${cx - neckHalfW - 2.2} 86.6 L ${cx - 20.6} 97.6 M ${cx - 17.6} 105.6 L ${cx - 2.2} 124.2`}
              fill="none"
              stroke={suitLight}
              strokeWidth="0.9"
              strokeOpacity="0.42"
            />
            {/* Subtle pocket square on viewer right chest */}
            <polygon
              points={`${cx + 22},114.2 ${cx + 31.5},112.2 ${cx + 32.5},115.4 ${cx + 22.8},116.8`}
              fill={tieLight}
              fillOpacity="0.72"
            />
            <line
              x1={cx + 21.5}
              y1={115.8}
              x2={cx + 33}
              y2={114.5}
              stroke={suitDark}
              strokeWidth="1.2"
            />
            {/* Institutional antique-brass lapel pin */}
            <circle cx={cx + 14.5} cy={102.5} r="1.45" fill="#c8ae74" stroke="#14181e" strokeWidth="0.45" />
          </g>
        )}
      </g>
    );
  };

  return (
    <svg
      viewBox="0 0 120 124"
      width="100%"
      height="100%"
      preserveAspectRatio="xMidYMin slice"
      style={{ display: 'block' }}
      aria-label={`${politician.firstName} ${politician.lastName}`}
    >
      <defs>
        {/* Studio Backdrop Radial Lighting */}
        <radialGradient id={`${uid}-bg`} cx="36%" cy="24%" r="82%">
          <stop offset="0%" stopColor={bgLight} />
          <stop offset="52%" stopColor={bgMid} />
          <stop offset="100%" stopColor={bgDeep} />
        </radialGradient>

        {/* Warm Brass Rim Glow Behind Head */}
        <radialGradient id={`${uid}-rimHalo`} cx="50%" cy="44%" r="44%">
          <stop offset="0%" stopColor="#e5cfa0" stopOpacity="0.2" />
          <stop offset="58%" stopColor="#c8ae74" stopOpacity="0.06" />
          <stop offset="100%" stopColor="#12171d" stopOpacity="0" />
        </radialGradient>

        {/* Painterly Skin Directional Gradient */}
        <linearGradient id={`${uid}-skin`} x1="16%" y1="18%" x2="88%" y2="82%">
          <stop offset="0%" stopColor={skinHighlight} />
          <stop offset="48%" stopColor={skinBase} />
          <stop offset="84%" stopColor={skinMidShadow} />
          <stop offset="100%" stopColor={skinDeepShadow} />
        </linearGradient>

        {/* Neck Directional Gradient */}
        <linearGradient id={`${uid}-neck`} x1="18%" y1="0%" x2="88%" y2="100%">
          <stop offset="0%" stopColor={skinBase} />
          <stop offset="55%" stopColor={skinMidShadow} />
          <stop offset="100%" stopColor={skinDeepShadow} />
        </linearGradient>

        {/* Hair Gradient (front & back) */}
        <linearGradient id={`${uid}-hairMain`} x1="20%" y1="10%" x2="84%" y2="92%">
          <stop offset="0%" stopColor={hairHighlight} />
          <stop offset="38%" stopColor={hairMain} />
          <stop offset="100%" stopColor={hairDark} />
        </linearGradient>
        <linearGradient id={`${uid}-hairBack`} x1="20%" y1="10%" x2="80%" y2="95%">
          <stop offset="0%" stopColor={hairMain} />
          <stop offset="100%" stopColor={hairDark} />
        </linearGradient>
        <linearGradient id={`${uid}-beardGrad`} x1="20%" y1="0%" x2="85%" y2="100%">
          <stop offset="0%" stopColor={hairMain} />
          <stop offset="65%" stopColor={hairDark} />
          <stop offset="100%" stopColor={mixHex(hairDark, '#090808', 0.35)} />
        </linearGradient>

        {/* Suit / Shirt / Tie Gradients */}
        <linearGradient id={`${uid}-suitGrad`} x1="14%" y1="12%" x2="88%" y2="92%">
          <stop offset="0%" stopColor={suitLight} />
          <stop offset="42%" stopColor={suitBase} />
          <stop offset="100%" stopColor={suitDark} />
        </linearGradient>
        <linearGradient id={`${uid}-shirtGrad`} x1="25%" y1="0%" x2="75%" y2="100%">
          <stop offset="0%" stopColor="#f0ebe0" />
          <stop offset="60%" stopColor="#dfd9cc" />
          <stop offset="100%" stopColor="#bfb8a8" />
        </linearGradient>
        <linearGradient id={`${uid}-tieGrad`} x1="15%" y1="0%" x2="85%" y2="100%">
          <stop offset="0%" stopColor={tieLight} />
          <stop offset="45%" stopColor={tieBase} />
          <stop offset="100%" stopColor={tieDark} />
        </linearGradient>

        {/* Studio Vignette */}
        <radialGradient id={`${uid}-vignette`} cx="50%" cy="46%" r="64%">
          <stop offset="56%" stopColor="#0a0e13" stopOpacity="0" />
          <stop offset="100%" stopColor="#070a0e" stopOpacity="0.54" />
        </radialGradient>

        {/* Fine Archival Canvas Grain Pattern */}
        <pattern
          id={`${uid}-grain`}
          width="6"
          height="6"
          patternUnits="userSpaceOnUse"
        >
          <rect x="0" y="0" width="1" height="1" fill="#ece7da" fillOpacity="0.045" />
          <rect x="3" y="2" width="1" height="1" fill="#080b0f" fillOpacity="0.06" />
          <rect x="1" y="4" width="1" height="1" fill="#ece7da" fillOpacity="0.035" />
          <rect x="4" y="5" width="1" height="1" fill="#080b0f" fillOpacity="0.05" />
        </pattern>

        {/* Face Silhouette Clip Path */}
        <clipPath id={`${uid}-faceClip`}>
          <path d={headPath} />
        </clipPath>
      </defs>

      {/* LAYER 1: Studio Backdrop & Warm Rim Halo */}
      <rect x="0" y="0" width="120" height="124" fill={`url(#${uid}-bg)`} />
      {/* Subtle studio drapery shadows */}
      <ellipse cx="14" cy="60" rx="22" ry="74" fill="#080c10" fillOpacity="0.2" />
      <ellipse cx="108" cy="64" rx="24" ry="76" fill="#080c10" fillOpacity="0.28" />
      <rect x="0" y="0" width="120" height="124" fill={`url(#${uid}-rimHalo)`} />

      {/* LAYER 2: Back Hair (for wavy_bob, updo, longer styles) */}
      {renderBackHair()}

      {/* LAYER 3: Tailored Suit / Blazer / Military Uniform */}
      {renderAttire()}

      {/* LAYER 4: Sculpted Neck & Chin Cast Shadow */}
      <g>
        <path
          d={`
            M ${cx - neckHalfW} 71
            L ${cx + neckHalfW} 71
            L ${cx + neckHalfW + 1.8} 91.5
            Q ${cx} 96.5, ${cx - neckHalfW - 1.8} 91.5
            Z
          `}
          fill={`url(#${uid}-neck)`}
        />
        {/* Sternocleidomastoid soft shadow on viewer-right side of neck */}
        <path
          d={`M ${cx + 2} 77 C ${cx + 5.5} 82, ${cx + 7} 87, ${cx + 8.5} 92`}
          fill="none"
          stroke={skinDeepShadow}
          strokeWidth="2.4"
          strokeOpacity="0.28"
          strokeLinecap="round"
        />
        {/* Deep sculpted chin cast shadow anchoring head in 3D */}
        <path
          d={`
            M ${cx - neckHalfW - 0.5} 74
            Q ${cx} 84.5, ${cx + neckHalfW + 0.5} 74
            L ${cx + neckHalfW + 0.5} 78.2
            Q ${cx} 87.2, ${cx - neckHalfW - 0.5} 78.2
            Z
          `}
          fill={skinDeepShadow}
          fillOpacity="0.52"
        />
      </g>

      {/* LAYER 5: Ears */}
      <g>
        {/* Left Ear (key-lit) */}
        <path
          d={`
            M ${cx - fw + 0.8} 47.2
            C ${cx - fw - 3.0} 47.0, ${cx - fw - 3.2} 57.5, ${cx - fw + 0.5} 59.5
            Z
          `}
          fill={skinBase}
        />
        <path
          d={`M ${cx - fw - 0.6} 50.2 Q ${cx - fw - 1.8} 53.5, ${cx - fw - 0.3} 56.5`}
          fill="none"
          stroke={skinDeepShadow}
          strokeWidth="1.0"
          strokeOpacity="0.45"
          strokeLinecap="round"
        />
        {/* Right Ear (shadow side) */}
        <path
          d={`
            M ${cx + fw - 0.8} 47.2
            C ${cx + fw + 3.0} 47.0, ${cx + fw + 3.2} 57.5, ${cx + fw - 0.5} 59.5
            Z
          `}
          fill={skinMidShadow}
        />
        <path
          d={`M ${cx + fw + 0.6} 50.2 Q ${cx + fw + 1.8} 53.5, ${cx + fw + 0.3} 56.5`}
          fill="none"
          stroke={skinDeepShadow}
          strokeWidth="1.0"
          strokeOpacity="0.55"
          strokeLinecap="round"
        />
        {hasEarrings && (
          <>
            <circle cx={cx - fw - 0.7} cy={59.5} r="1.25" fill="#e5d7b5" stroke="#5b4e38" strokeWidth="0.35" />
            <circle cx={cx + fw + 0.7} cy={59.5} r="1.25" fill="#c8b791" stroke="#473c2a" strokeWidth="0.35" />
          </>
        )}
      </g>

      {/* LAYER 6: Sculpted Face & Painterly Skin Planes */}
      <path d={headPath} fill={`url(#${uid}-skin)`} />

      <g clipPath={`url(#${uid}-faceClip)`}>
        {/* Forehead dome studio key light */}
        <ellipse
          cx={cx - 5.5}
          cy={34.5}
          rx={10.5}
          ry={5.8}
          fill={skinHighlight}
          fillOpacity="0.42"
        />
        {/* Left cheekbone key highlight */}
        <ellipse
          cx={cx - 10.5}
          cy={57.5}
          rx={5.8}
          ry={4.2}
          fill={skinHighlight}
          fillOpacity="0.28"
        />
        {/* Natural cheek blood-warmth glaze */}
        <ellipse
          cx={cx - 10.2}
          cy={59.2}
          rx={5.6}
          ry={3.4}
          fill={cheekTint}
          fillOpacity={isFemale ? 0.19 : 0.12}
        />
        <ellipse
          cx={cx + 10.2}
          cy={59.2}
          rx={5.2}
          ry={3.2}
          fill={cheekTint}
          fillOpacity={isFemale ? 0.14 : 0.09}
        />
        {/* Right temple & cheek sculptural shadow plane */}
        <path
          d={`
            M ${cx + 11} 24
            C ${cx + 16} 36, ${cx + 14.5} 52, ${cx + 10.5} 67
            C ${cx + 8} 73, ${cx + 4} 77, ${cx} 79
            L ${cx + fw + 4} 79
            L ${cx + fw + 4} 20
            Z
          `}
          fill={skinDeepShadow}
          fillOpacity="0.22"
        />
        {/* Orbital eye-socket depth recesses */}
        <ellipse cx={leftEyeX} cy={eyeY - 0.8} rx={6.0} ry={3.3} fill={skinMidShadow} fillOpacity="0.24" />
        <ellipse cx={rightEyeX} cy={eyeY - 0.8} rx={6.0} ry={3.3} fill={skinDeepShadow} fillOpacity="0.28" />
        {/* Warm reflected studio rim light along shadow-side jaw edge */}
        <path
          d={`M ${cx + fw - 1.2} 49 C ${cx + fw - 1.6} 60, ${cx + jw * 0.85} 69, ${cx + 5.5} ${chinY - 1.2}`}
          fill="none"
          stroke={skinRim}
          strokeWidth="1.45"
          strokeOpacity="0.32"
          strokeLinecap="round"
        />
        {/* Chin light apex */}
        <ellipse cx={cx - 1.2} cy={chinY - 4.2} rx={3.6} ry={2.0} fill={skinHighlight} fillOpacity="0.3" />
      </g>

      {/* LAYER 7: Facial Hair (Stubble / Trimmed Beard) */}
      {renderFacialHair()}

      {/* LAYER 8: Eyes, Eyebrows, Nose, Mouth & Age Lines */}
      <g>
        {/* Left & Right Eyes */}
        {[
          { ex: leftEyeX, dir: -1 },
          { ex: rightEyeX, dir: 1 },
        ].map(({ ex, dir }) => (
          <g key={ex}>
            {/* Upper eyelid crease */}
            <path
              d={`M ${ex - 4.3} ${eyeY - 2.3} Q ${ex} ${eyeY - 4.1}, ${ex + 4.3} ${eyeY - 2.2}`}
              fill="none"
              stroke={skinDeepShadow}
              strokeWidth="0.75"
              strokeOpacity="0.48"
              strokeLinecap="round"
            />
            {/* Almond sclera */}
            <path
              d={`M ${ex - 4.1} ${eyeY + 0.1} Q ${ex} ${eyeY - 2.5}, ${ex + 4.1} ${eyeY + 0.1} Q ${ex} ${eyeY + 2.1}, ${ex - 4.1} ${eyeY + 0.1} Z`}
              fill="#eae5dc"
            />
            {/* Iris outer limbal ring */}
            <circle cx={ex} cy={eyeY + 0.05} r="2.0" fill="#1e1c1b" />
            {/* Colored iris */}
            <circle cx={ex} cy={eyeY + 0.05} r="1.65" fill={irisColor} />
            {/* Pupil */}
            <circle cx={ex} cy={eyeY + 0.05} r="0.92" fill="#0d0e10" />
            {/* Upper eyelid shadow cast across top of sclera/iris */}
            <path
              d={`M ${ex - 3.9} ${eyeY - 0.3} Q ${ex} ${eyeY - 2.2}, ${ex + 3.9} ${eyeY - 0.3} Q ${ex} ${eyeY - 1.0}, ${ex - 3.9} ${eyeY - 0.3} Z`}
              fill="#1b1514"
              fillOpacity="0.28"
            />
            {/* Specular studio catchlight (key light at 10 o'clock) */}
            <circle cx={ex - 0.65} cy={eyeY - 0.55} r="0.52" fill="#fffaf0" fillOpacity="0.92" />
            {/* Upper lash line */}
            <path
              d={`M ${ex - 4.3} ${eyeY + 0.1} Q ${ex + dir * 0.3} ${eyeY - 2.65}, ${ex + 4.3} ${eyeY + 0.15}`}
              fill="none"
              stroke="#1d1716"
              strokeWidth={isFemale ? '1.3' : '1.05'}
              strokeLinecap="round"
            />
            {/* Subtle lower eyelid rim */}
            <path
              d={`M ${ex - 3.4} ${eyeY + 1.0} Q ${ex} ${eyeY + 2.2}, ${ex + 3.4} ${eyeY + 0.95}`}
              fill="none"
              stroke={skinDeepShadow}
              strokeWidth="0.6"
              strokeOpacity="0.38"
              strokeLinecap="round"
            />
          </g>
        ))}

        {/* Sculpted Eyebrows */}
        <path
          d={`
            M ${leftEyeX - 5.2} ${45.2 + browTilt}
            Q ${leftEyeX - 0.5} ${isFemale ? 42.6 : 43.2}, ${leftEyeX + 4.8} ${44.6 - browTilt * 0.5}
            Q ${leftEyeX - 0.2} ${isFemale ? 43.8 : 44.7}, ${leftEyeX - 5.2} ${45.8 + browTilt}
            Z
          `}
          fill={browColor}
          fillOpacity="0.88"
        />
        <path
          d={`
            M ${rightEyeX + 5.2} ${45.2 + browTilt}
            Q ${rightEyeX + 0.5} ${isFemale ? 42.6 : 43.2}, ${rightEyeX - 4.8} ${44.6 - browTilt * 0.5}
            Q ${rightEyeX + 0.2} ${isFemale ? 43.8 : 44.7}, ${rightEyeX + 5.2} ${45.8 + browTilt}
            Z
          `}
          fill={browColor}
          fillOpacity="0.9"
        />

        {/* Painterly Nose (shadow flank + key bridge highlight + nostrils) */}
        <path
          d={`M ${cx + 2.2} 47.5 C ${cx + 2.8} 52.5, ${cx + 3.6} 57.0, ${cx + 4.0} 59.8 C ${cx + 2.5} 61.8, ${cx - 1.5} 62.0, ${cx - 3.6} 60.2`}
          fill="none"
          stroke={skinDeepShadow}
          strokeWidth="1.25"
          strokeOpacity="0.36"
          strokeLinecap="round"
        />
        {/* Soft shadow plane down right side of nose */}
        <path
          d={`M ${cx + 0.8} 47.5 L ${cx + 3.6} 59.5 Q ${cx + 1.2} 61.5, ${cx - 0.4} 60.4 L ${cx + 0.4} 49.5 Z`}
          fill={skinMidShadow}
          fillOpacity="0.28"
        />
        {/* Key-light strip along left nose bridge & nose tip */}
        <path
          d={`M ${cx - 0.8} 48.5 L ${cx - 1.2} 58.6`}
          fill="none"
          stroke={skinHighlight}
          strokeWidth="1.65"
          strokeOpacity="0.58"
          strokeLinecap="round"
        />
        <ellipse cx={cx - 0.4} cy={59.5} rx={2.1} ry={1.3} fill={skinHighlight} fillOpacity="0.45" />
        {/* Delicate nostrils */}
        <ellipse cx={cx - 2.3} cy={60.4} rx={1.15} ry={0.55} fill={skinDeepShadow} fillOpacity="0.52" />
        <ellipse cx={cx + 2.4} cy={60.4} rx={1.15} ry={0.55} fill={skinDeepShadow} fillOpacity="0.58" />
        {/* Subtle philtrum dimple */}
        <path
          d={`M ${cx - 1.1} 62.4 Q ${cx} 64.5, ${cx + 1.1} 62.4`}
          fill="none"
          stroke={skinMidShadow}
          strokeWidth="0.7"
          strokeOpacity="0.32"
        />

        {/* Composed Statesman/Stateswoman Mouth */}
        <g>
          {/* Upper lip */}
          <path
            d={`
              M ${cx - 6.3} 68.3
              Q ${cx - 2.6} 66.8, ${cx} 67.5
              Q ${cx + 2.6} 66.8, ${cx + 6.3} 68.3
              Q ${cx} 69.1, ${cx - 6.3} 68.3
              Z
            `}
            fill={lipUpper}
          />
          {/* Lower lip */}
          <path
            d={`
              M ${cx - 5.7} 68.4
              Q ${cx} 69.0, ${cx + 5.7} 68.4
              Q ${cx + 2.5} 71.3, ${cx} 71.3
              Q ${cx - 2.5} 71.3, ${cx - 5.7} 68.4
              Z
            `}
            fill={lipLower}
          />
          {/* Lip parting crease */}
          <path
            d={`M ${cx - 6.5} 68.2 Q ${cx} 69.0, ${cx + 6.5} 68.2`}
            fill="none"
            stroke="#4c2824"
            strokeWidth="0.82"
            strokeOpacity="0.72"
            strokeLinecap="round"
          />
          {/* Soft lower lip catchlight */}
          <path
            d={`M ${cx - 2.2} 69.9 Q ${cx} 70.4, ${cx + 1.8} 69.9`}
            fill="none"
            stroke={skinHighlight}
            strokeWidth="0.8"
            strokeOpacity="0.38"
            strokeLinecap="round"
          />
          {/* Mentolabial crease shadow below lower lip */}
          <path
            d={`M ${cx - 3.6} 72.8 Q ${cx} 73.7, ${cx + 3.6} 72.8`}
            fill="none"
            stroke={skinDeepShadow}
            strokeWidth="0.95"
            strokeOpacity="0.34"
            strokeLinecap="round"
          />
        </g>

        {/* Mustache overlay */}
        {renderMustache()}

        {/* Age Lines (0 = smooth, 1 = mature statesman, 2 = elder gravitas) */}
        {spec.ageLines >= 1 && (
          <g fill="none" stroke={skinDeepShadow} strokeLinecap="round">
            {/* Nasolabial folds */}
            <path
              d={`M ${cx - 5.4} 60.5 C ${cx - 7.8} 63.6, ${cx - 8.8} 66.8, ${cx - 8.2} 69.8`}
              strokeWidth="0.8"
              strokeOpacity={spec.ageLines === 2 ? '0.36' : '0.22'}
            />
            <path
              d={`M ${cx + 5.4} 60.5 C ${cx + 7.8} 63.6, ${cx + 8.8} 66.8, ${cx + 8.2} 69.8`}
              strokeWidth="0.85"
              strokeOpacity={spec.ageLines === 2 ? '0.42' : '0.26'}
            />
            {/* Gentle under-eye maturity shadow */}
            <path
              d={`M ${leftEyeX - 3.5} ${eyeY + 3.0} Q ${leftEyeX} ${eyeY + 4.0}, ${leftEyeX + 3.0} ${eyeY + 2.9}`}
              strokeWidth="0.65"
              strokeOpacity={spec.ageLines === 2 ? '0.32' : '0.18'}
            />
            <path
              d={`M ${rightEyeX - 3.0} ${eyeY + 2.9} Q ${rightEyeX} ${eyeY + 4.0}, ${rightEyeX + 3.5} ${eyeY + 3.0}`}
              strokeWidth="0.65"
              strokeOpacity={spec.ageLines === 2 ? '0.34' : '0.2'}
            />
            {/* Forehead line 1 */}
            <path
              d={`M ${cx - 9.5} 37.2 Q ${cx} 36.2, ${cx + 9.5} 37.2`}
              strokeWidth="0.65"
              strokeOpacity={spec.ageLines === 2 ? '0.3' : '0.16'}
            />
          </g>
        )}

        {spec.ageLines === 2 && (
          <g fill="none" stroke={skinDeepShadow} strokeLinecap="round">
            {/* Second forehead line */}
            <path d={`M ${cx - 8.0} 34.0 Q ${cx} 33.2, ${cx + 8.0} 34.0`} strokeWidth="0.65" strokeOpacity="0.26" />
            {/* Glabella authority furrow between brows */}
            <line x1={cx - 1.3} y1={43.0} x2={cx - 1.1} y2={46.0} strokeWidth="0.65" strokeOpacity="0.28" />
            <line x1={cx + 1.3} y1={43.0} x2={cx + 1.1} y2={46.0} strokeWidth="0.65" strokeOpacity="0.28" />
            {/* Subtle crow's feet */}
            <path d={`M ${leftEyeX - 4.8} ${eyeY + 0.4} L ${leftEyeX - 6.8} ${eyeY - 0.5}`} strokeWidth="0.55" strokeOpacity="0.26" />
            <path d={`M ${rightEyeX + 4.8} ${eyeY + 0.4} L ${rightEyeX + 6.8} ${eyeY - 0.5}`} strokeWidth="0.55" strokeOpacity="0.26" />
          </g>
        )}
      </g>

      {/* LAYER 9: Front Hair */}
      {renderFrontHair()}

      {/* LAYER 10: Executive Glasses */}
      {spec.glasses && (
        <g>
          {/* Temple arms */}
          <line
            x1={cx - fw - 0.8}
            y1={eyeY - 0.8}
            x2={leftEyeX - 6.2}
            y2={eyeY - 0.5}
            stroke={glassesFrame}
            strokeWidth="1.05"
          />
          <line
            x1={cx + fw + 0.8}
            y1={eyeY - 0.8}
            x2={rightEyeX + 6.2}
            y2={eyeY - 0.5}
            stroke={glassesFrame}
            strokeWidth="1.05"
          />
          {/* Bridge */}
          <path
            d={`M ${leftEyeX + 6.2} ${eyeY - 0.6} Q ${cx} ${eyeY - 1.7}, ${rightEyeX - 6.2} ${eyeY - 0.6}`}
            fill="none"
            stroke={glassesFrame}
            strokeWidth="1.15"
          />
          {/* Left lens */}
          <rect
            x={leftEyeX - 6.3}
            y={eyeY - 4.2}
            width="12.6"
            height="8.6"
            rx="2.6"
            fill="#e4edf5"
            fillOpacity="0.09"
            stroke={glassesFrame}
            strokeWidth="1.2"
          />
          {/* Right lens */}
          <rect
            x={rightEyeX - 6.3}
            y={eyeY - 4.2}
            width="12.6"
            height="8.6"
            rx="2.6"
            fill="#e4edf5"
            fillOpacity="0.09"
            stroke={glassesFrame}
            strokeWidth="1.2"
          />
          {/* Subtle glass reflection streaks */}
          <line
            x1={leftEyeX - 4.4}
            y1={eyeY + 2.4}
            x2={leftEyeX - 1.2}
            y2={eyeY - 2.6}
            stroke="#fffaf0"
            strokeWidth="1.15"
            strokeOpacity="0.22"
            strokeLinecap="round"
          />
          <line
            x1={rightEyeX - 4.4}
            y1={eyeY + 2.4}
            x2={rightEyeX - 1.2}
            y2={eyeY - 2.6}
            stroke="#fffaf0"
            strokeWidth="1.15"
            strokeOpacity="0.18"
            strokeLinecap="round"
          />
        </g>
      )}

      {/* LAYER 11: Archival Canvas Grain & Photographic Studio Vignette */}
      <rect x="0" y="0" width="120" height="124" fill={`url(#${uid}-grain)`} />
      <rect x="0" y="0" width="120" height="124" fill={`url(#${uid}-vignette)`} />
    </svg>
  );
};

/* ============================================================================
   PoliticianPortrait Component (HOI4 Institutional Frame + Bespoke / SVG Fallback)
   ============================================================================ */

export const PoliticianPortrait: React.FC<PoliticianPortraitProps> = ({
  politician,
  iso2,
  size = 56,
  showFlagBadge = false,
  rounded = 6,
}) => {
  const rawId = useId();
  const uid = rawId.replace(/:/g, '');
  const [failedUrl, setFailedUrl] = useState<string | null>(null);

  const resolvedPortrait = useMemo(
    () => resolvePoliticianPortraitUrl(politician, iso2),
    [
      politician.id,
      politician.firstName,
      politician.portraitKey,
      politician.gender,
      politician.ministryId,
      politician.birthplace,
      politician.portrait?.uniform,
      politician.portrait?.skinTone,
      iso2,
    ]
  );

  const imageUrl = resolvedPortrait.url;
  const imgFailed = failedUrl !== null && failedUrl === imageUrl;
  const useImage = Boolean(imageUrl) && !imgFailed;
  const isActiveMinister = politician.ministryId !== null;
  const inScandal = Boolean(politician.inScandal);

  const borderColor = inScandal
    ? 'rgba(194, 93, 93, 0.72)'
    : isActiveMinister
      ? 'rgba(200, 174, 116, 0.48)'
      : 'rgba(154, 165, 177, 0.30)';

  const flagSize = Math.max(10, Math.min(16, Math.round(size * 0.24)));

  return (
    <div
      style={{
        position: 'relative',
        width: size,
        height: size,
        flexShrink: 0,
        borderRadius: rounded,
        overflow: 'hidden',
        backgroundColor: '#12161c',
        border: `1px solid ${borderColor}`,
        boxShadow: inScandal
          ? '0 3px 10px rgba(0, 0, 0, 0.55), 0 0 0 1px rgba(194, 93, 93, 0.22)'
          : isActiveMinister
            ? '0 3px 10px rgba(0, 0, 0, 0.55), 0 0 0 1px rgba(200, 174, 116, 0.14)'
            : '0 3px 8px rgba(0, 0, 0, 0.45)',
      }}
      title={`${politician.firstName} ${politician.lastName} — ${politician.roleTitle}`}
    >
      {useImage && imageUrl ? (
        <>
          <img
            src={imageUrl}
            alt={`${politician.firstName} ${politician.lastName}`}
            onError={() => setFailedUrl(imageUrl)}
            style={{
              width: '100%',
              height: '100%',
              objectFit: 'cover',
              objectPosition: 'center top',
              display: 'block',
              filter: resolvedPortrait.filterCss,
              transform: resolvedPortrait.mirror ? 'scaleX(-1)' : undefined,
            }}
          />
          {/* Warm archival vignette so bespoke portraits blend cleanly into the war-room UI */}
          <div
            style={{
              position: 'absolute',
              inset: 0,
              pointerEvents: 'none',
              background:
                'radial-gradient(circle at 50% 42%, rgba(200, 174, 116, 0.04) 48%, rgba(9, 12, 17, 0.52) 100%)',
            }}
          />
        </>
      ) : (
        <PainterlyPortraitSvg politician={politician} uid={uid} />
      )}

      {/* Crisp HOI4 Inner Frame Bevel & Shadow Vignette */}
      <div
        style={{
          position: 'absolute',
          inset: 0,
          pointerEvents: 'none',
          borderRadius: Math.max(0, rounded - 1),
          boxShadow:
            'inset 0 0 0 1px rgba(236, 231, 218, 0.09), inset 0 -10px 18px rgba(6, 9, 13, 0.46), inset 0 3px 8px rgba(6, 9, 13, 0.28)',
        }}
      />

      {/* Subtle Corner Brass Ticks for Large Dossier Portraits */}
      {size >= 68 && (
        <>
          <span
            style={{
              position: 'absolute',
              top: 3,
              left: 3,
              width: 6,
              height: 6,
              borderTop: `1.5px solid ${inScandal ? 'rgba(194, 93, 93, 0.8)' : 'rgba(200, 174, 116, 0.65)'}`,
              borderLeft: `1.5px solid ${inScandal ? 'rgba(194, 93, 93, 0.8)' : 'rgba(200, 174, 116, 0.65)'}`,
              pointerEvents: 'none',
            }}
          />
          <span
            style={{
              position: 'absolute',
              bottom: 3,
              left: 3,
              width: 6,
              height: 6,
              borderBottom: `1.5px solid ${inScandal ? 'rgba(194, 93, 93, 0.8)' : 'rgba(200, 174, 116, 0.65)'}`,
              borderLeft: `1.5px solid ${inScandal ? 'rgba(194, 93, 93, 0.8)' : 'rgba(200, 174, 116, 0.65)'}`,
              pointerEvents: 'none',
            }}
          />
        </>
      )}

      {/* Subtle Crimson Scandal Corner Marker */}
      {inScandal && (
        <div
          title={politician.scandalHeadline || 'Coinvolto in scandalo attivo'}
          style={{
            position: 'absolute',
            top: 3,
            right: 3,
            width: size >= 64 ? 14 : 11,
            height: size >= 64 ? 14 : 11,
            borderRadius: 3,
            backgroundColor: '#b34646',
            border: '1px solid #f0d7d7',
            boxShadow: '0 1px 4px rgba(0, 0, 0, 0.7)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            color: '#f9ecec',
            fontSize: size >= 64 ? 9.5 : 8,
            fontWeight: 800,
            lineHeight: 1,
          }}
        >
          !
        </div>
      )}

      {/* Optional Corner National Flag Badge */}
      {showFlagBadge && iso2 && (
        <div
          style={{
            position: 'absolute',
            bottom: 2,
            right: 2,
            padding: 1,
            borderRadius: 3,
            backgroundColor: 'rgba(12, 16, 22, 0.88)',
            border: '1px solid rgba(200, 174, 116, 0.35)',
            lineHeight: 0,
            boxShadow: '0 1px 4px rgba(0, 0, 0, 0.65)',
          }}
        >
          <FlagBadge iso2={iso2} size={flagSize} />
        </div>
      )}
    </div>
  );
};
