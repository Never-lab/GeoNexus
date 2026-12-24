import React, { useEffect, useMemo, useRef } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import earcut from 'earcut';
import { MapMode, Nation, WarRecord } from '../engine/types';
import { PLANT_BLUEPRINTS } from '../engine/constants';
import { GeoCountryFeature, loadWorldGeography } from '../data/geoLoader';
import { HOI4_MAP_COLORS, resolveHoi4NationTint } from '../data/hoi4Palette';

export type GlobeGraphicsQuality = 'high' | 'balanced' | 'performance';

export interface GlobeGraphicsSettings {
  quality: GlobeGraphicsQuality;
  capDpr: boolean;
  reducedAnimations: boolean;
  showFps: boolean;
}

const DEFAULT_GLOBE_GRAPHICS: GlobeGraphicsSettings = {
  quality: 'high',
  capDpr: false,
  reducedAnimations: false,
  showFps: false,
};

function computeGlobeDpr(gfx: GlobeGraphicsSettings): number {
  const nativeDpr = window.devicePixelRatio || 1;
  if (gfx.capDpr || gfx.quality === 'performance') {
    return 1;
  }
  if (gfx.quality === 'balanced') {
    return Math.min(nativeDpr, 1.25);
  }
  return Math.min(nativeDpr, 2);
}

export interface Globe3DProps {
  nations: Record<string, Nation>;
  playerNationIso: string;
  selectedNationIso: string | null;
  mapMode: MapMode;
  activeWars: WarRecord[];
  focusTarget: { lat: number; lon: number; nonce: number } | null;
  autoRotate?: boolean;
  graphicsSettings?: GlobeGraphicsSettings;
  onFpsUpdate?: (fps: number) => void;
  onSelectNation: (isoNum: string) => void;
  onHoverNation?: (isoNum: string | null, screenPos?: { x: number; y: number }) => void;
}

const DEG2RAD = Math.PI / 180;
const OCEAN_RADIUS = 2.0;
const GRATICULE_RADIUS = 2.003;
const COUNTRY_RADIUS = 2.009;
const BORDER_RADIUS = 2.013;
const HIGHLIGHT_BORDER_RADIUS = 2.0165;
const INNER_ATMO_RADIUS = 2.02;
const OUTER_ATMO_RADIUS = 2.2;

const MAX_ARC_DEG = 6.0;
const MAX_SUBDIV_DEPTH = 5;

const UP_AXIS = new THREE.Vector3(0, 1, 0);
const REF_AXIS_Z = new THREE.Vector3(0, 0, 1);
const ORIGIN_VEC = new THREE.Vector3(0, 0, 0);
const GLOBE_COUNTRY_SPHERE = new THREE.Sphere(ORIGIN_VEC, COUNTRY_RADIUS + 0.02);
const GLOBE_OCEAN_SPHERE = new THREE.Sphere(ORIGIN_VEC, OCEAN_RADIUS);

// Module-level scratch vectors to eliminate GC churn during geometry build & raycasting
const TRI_VA = new THREE.Vector3();
const TRI_VB = new THREE.Vector3();
const TRI_VC = new THREE.Vector3();
const SCRATCH_RAY_HIT = new THREE.Vector3();
const SCRATCH_OCEAN_HIT = new THREE.Vector3();
const SCRATCH_RING_POS = new THREE.Vector3();
const SCRATCH_RING_LOOK = new THREE.Vector3();
const SCRATCH_OVERLAY_NORMAL = new THREE.Vector3();

interface CountryMeshRecord {
  isoNum: string;
  mesh: THREE.Mesh<THREE.BufferGeometry, THREE.MeshPhongMaterial>;
  borderPositions: Float32Array;
  baseColor: THREE.Color;
  baseEmissive: THREE.Color;
  baseIntensity: number;
  colorSig: string;
  appliedSelected: boolean;
  appliedHovered: boolean;
}

interface AnimatedPulseDot {
  mesh: THREE.Mesh;
  curve: THREE.QuadraticBezierCurve3;
  speed: number;
  offset: number;
}

interface PulsingOverlayItem {
  object: THREE.Object3D;
  baseScale: number;
  amp: number;
  speed: number;
  phase: number;
  material?: THREE.MeshBasicMaterial;
  baseOpacity?: number;
}

interface CameraTween {
  startQuat: THREE.Quaternion;
  endQuat: THREE.Quaternion;
  startDist: number;
  endDist: number;
  startTime: number;
  duration: number;
}

function latLonToVec3(
  lat: number,
  lon: number,
  radius: number,
  target = new THREE.Vector3()
): THREE.Vector3 {
  const phi = (90 - lat) * DEG2RAD;
  const theta = (lon + 180) * DEG2RAD;
  const sinPhi = Math.sin(phi);
  target.set(
    -radius * sinPhi * Math.cos(theta),
    radius * Math.cos(phi),
    radius * sinPhi * Math.sin(theta)
  );
  return target;
}

function approxArcDeg(lon1: number, lat1: number, lon2: number, lat2: number): number {
  const dLat = lat2 - lat1;
  const dLon = lon2 - lon1;
  const cosLat = Math.max(0.12, Math.cos(((lat1 + lat2) * 0.5) * DEG2RAD));
  return Math.hypot(dLon * cosLat, dLat);
}

function emitSphericalTriangle(
  aLon: number,
  aLat: number,
  bLon: number,
  bLat: number,
  cLon: number,
  cLat: number,
  radius: number,
  positions: number[],
  normals: number[]
): void {
  const vA = latLonToVec3(aLat, aLon, radius, TRI_VA);
  const vB = latLonToVec3(bLat, bLon, radius, TRI_VB);
  const vC = latLonToVec3(cLat, cLon, radius, TRI_VC);

  const abX = vB.x - vA.x;
  const abY = vB.y - vA.y;
  const abZ = vB.z - vA.z;
  const acX = vC.x - vA.x;
  const acY = vC.y - vA.y;
  const acZ = vC.z - vA.z;

  const crossX = abY * acZ - abZ * acY;
  const crossY = abZ * acX - abX * acZ;
  const crossZ = abX * acY - abY * acX;

  // Ensure counter-clockwise winding viewed from outside the sphere
  const outwardDot = crossX * vA.x + crossY * vA.y + crossZ * vA.z;
  const invR = 1 / radius;

  if (outwardDot >= 0) {
    positions.push(vA.x, vA.y, vA.z, vB.x, vB.y, vB.z, vC.x, vC.y, vC.z);
    normals.push(
      vA.x * invR, vA.y * invR, vA.z * invR,
      vB.x * invR, vB.y * invR, vB.z * invR,
      vC.x * invR, vC.y * invR, vC.z * invR
    );
  } else {
    positions.push(vA.x, vA.y, vA.z, vC.x, vC.y, vC.z, vB.x, vB.y, vB.z);
    normals.push(
      vA.x * invR, vA.y * invR, vA.z * invR,
      vC.x * invR, vC.y * invR, vC.z * invR,
      vB.x * invR, vB.y * invR, vB.z * invR
    );
  }
}

/**
 * Crack-free edge-length-based adaptive subdivision in (lon, lat) space before spherical projection.
 * Every edge's split decision depends solely on its two endpoints, preventing T-junction gaps.
 */
function subdivideAndProjectTriangle(
  aLon: number,
  aLat: number,
  bLon: number,
  bLat: number,
  cLon: number,
  cLat: number,
  depth: number,
  radius: number,
  positions: number[],
  normals: number[]
): void {
  const splitAB = depth < MAX_SUBDIV_DEPTH && approxArcDeg(aLon, aLat, bLon, bLat) > MAX_ARC_DEG;
  const splitBC = depth < MAX_SUBDIV_DEPTH && approxArcDeg(bLon, bLat, cLon, cLat) > MAX_ARC_DEG;
  const splitCA = depth < MAX_SUBDIV_DEPTH && approxArcDeg(cLon, cLat, aLon, aLat) > MAX_ARC_DEG;

  const count = (splitAB ? 1 : 0) + (splitBC ? 1 : 0) + (splitCA ? 1 : 0);

  if (count === 0) {
    emitSphericalTriangle(aLon, aLat, bLon, bLat, cLon, cLat, radius, positions, normals);
    return;
  }

  const mABLon = (aLon + bLon) * 0.5;
  const mABLat = (aLat + bLat) * 0.5;
  const mBCLon = (bLon + cLon) * 0.5;
  const mBCLat = (bLat + cLat) * 0.5;
  const mCALon = (cLon + aLon) * 0.5;
  const mCALat = (cLat + aLat) * 0.5;
  const nextDepth = depth + 1;

  if (count === 3) {
    subdivideAndProjectTriangle(aLon, aLat, mABLon, mABLat, mCALon, mCALat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mABLon, mABLat, bLon, bLat, mBCLon, mBCLat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mCALon, mCALat, mBCLon, mBCLat, cLon, cLat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mABLon, mABLat, mBCLon, mBCLat, mCALon, mCALat, nextDepth, radius, positions, normals);
    return;
  }

  if (count === 2) {
    if (!splitCA) {
      subdivideAndProjectTriangle(mABLon, mABLat, bLon, bLat, mBCLon, mBCLat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(aLon, aLat, mABLon, mABLat, mBCLon, mBCLat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(aLon, aLat, mBCLon, mBCLat, cLon, cLat, nextDepth, radius, positions, normals);
    } else if (!splitAB) {
      subdivideAndProjectTriangle(mBCLon, mBCLat, cLon, cLat, mCALon, mCALat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(bLon, bLat, mBCLon, mBCLat, mCALon, mCALat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(bLon, bLat, mCALon, mCALat, aLon, aLat, nextDepth, radius, positions, normals);
    } else {
      subdivideAndProjectTriangle(mCALon, mCALat, aLon, aLat, mABLon, mABLat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(cLon, cLat, mCALon, mCALat, mABLon, mABLat, nextDepth, radius, positions, normals);
      subdivideAndProjectTriangle(cLon, cLat, mABLon, mABLat, bLon, bLat, nextDepth, radius, positions, normals);
    }
    return;
  }

  // Exactly 1 edge split
  if (splitAB) {
    subdivideAndProjectTriangle(aLon, aLat, mABLon, mABLat, cLon, cLat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mABLon, mABLat, bLon, bLat, cLon, cLat, nextDepth, radius, positions, normals);
  } else if (splitBC) {
    subdivideAndProjectTriangle(bLon, bLat, mBCLon, mBCLat, aLon, aLat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mBCLon, mBCLat, cLon, cLat, aLon, aLat, nextDepth, radius, positions, normals);
  } else {
    subdivideAndProjectTriangle(cLon, cLat, mCALon, mCALat, bLon, bLat, nextDepth, radius, positions, normals);
    subdivideAndProjectTriangle(mCALon, mCALat, aLon, aLat, bLon, bLat, nextDepth, radius, positions, normals);
  }
}

function unwrapRingLongitude(ring: number[][], refLon?: number): Array<[number, number]> {
  let len = ring.length;
  if (
    len > 3 &&
    Math.abs(ring[0][0] - ring[len - 1][0]) < 1e-7 &&
    Math.abs(ring[0][1] - ring[len - 1][1]) < 1e-7
  ) {
    len -= 1;
  }
  const out: Array<[number, number]> = [];
  if (len < 3) return out;

  let firstLon = ring[0][0];
  if (refLon !== undefined) {
    while (firstLon - refLon > 180) firstLon -= 360;
    while (firstLon - refLon < -180) firstLon += 360;
  }

  let prevLon = firstLon;
  out.push([prevLon, ring[0][1]]);
  for (let i = 1; i < len; i++) {
    let lon = ring[i][0];
    const lat = ring[i][1];
    while (lon - prevLon > 180) lon -= 360;
    while (lon - prevLon < -180) lon += 360;
    out.push([lon, lat]);
    prevLon = lon;
  }
  return out;
}

function buildCountryGeometries(feature: GeoCountryFeature): {
  surfaceGeometry: THREE.BufferGeometry;
  borderPositions: Float32Array;
} {
  const triPositions: number[] = [];
  const triNormals: number[] = [];
  const borderPts: number[] = [];
  const p1 = new THREE.Vector3();
  const p2 = new THREE.Vector3();

  for (const polygon of feature.polygons) {
    if (!polygon || polygon.length === 0) continue;

    // Flatten continuously unwrapped outer ring + holes for earcut (prevents antimeridian ribbons on Russia/Fiji)
    const flatCoords: number[] = [];
    const holeIndices: number[] = [];
    let vertexCount = 0;
    let outerRefLon: number | undefined;

    for (let rIdx = 0; rIdx < polygon.length; rIdx++) {
      const ring = polygon[rIdx];
      if (!ring || ring.length < 3) continue;

      const unwrapped = unwrapRingLongitude(ring, rIdx === 0 ? undefined : outerRefLon);
      const len = unwrapped.length;
      if (len < 3) continue;

      if (rIdx === 0) {
        let lonSum = 0;
        for (let i = 0; i < len; i++) lonSum += unwrapped[i][0];
        outerRefLon = lonSum / len;
      } else {
        holeIndices.push(vertexCount);
      }

      for (let i = 0; i < len; i++) {
        flatCoords.push(unwrapped[i][0], unwrapped[i][1]);
      }
      vertexCount += len;

      // Build curved border line segments for this ring
      for (let i = 0; i < len; i++) {
        const cur = unwrapped[i];
        const nxt = unwrapped[(i + 1) % len];
        const lon1 = cur[0];
        const lat1 = cur[1];
        const lon2 = nxt[0];
        const lat2 = nxt[1];

        // Skip any polar seam edge
        if (Math.abs(lon2 - lon1) > 180) continue;
        if (lat1 <= -89.2 && lat2 <= -89.2) continue;

        const arc = approxArcDeg(lon1, lat1, lon2, lat2);
        const steps = Math.min(32, Math.max(1, Math.ceil(arc / 4.0)));
        for (let s = 0; s < steps; s++) {
          const t0 = s / steps;
          const t1 = (s + 1) / steps;
          latLonToVec3(lat1 + (lat2 - lat1) * t0, lon1 + (lon2 - lon1) * t0, BORDER_RADIUS, p1);
          latLonToVec3(lat1 + (lat2 - lat1) * t1, lon1 + (lon2 - lon1) * t1, BORDER_RADIUS, p2);
          borderPts.push(p1.x, p1.y, p1.z, p2.x, p2.y, p2.z);
        }
      }
    }

    if (flatCoords.length < 6) continue;

    const indices = earcut(flatCoords, holeIndices.length > 0 ? holeIndices : null, 2);
    for (let i = 0; i + 2 < indices.length; i += 3) {
      const ia = indices[i] * 2;
      const ib = indices[i + 1] * 2;
      const ic = indices[i + 2] * 2;

      subdivideAndProjectTriangle(
        flatCoords[ia],
        flatCoords[ia + 1],
        flatCoords[ib],
        flatCoords[ib + 1],
        flatCoords[ic],
        flatCoords[ic + 1],
        0,
        COUNTRY_RADIUS,
        triPositions,
        triNormals
      );
    }
  }

  const surfaceGeometry = new THREE.BufferGeometry();
  surfaceGeometry.setAttribute('position', new THREE.Float32BufferAttribute(triPositions, 3));
  surfaceGeometry.setAttribute('normal', new THREE.Float32BufferAttribute(triNormals, 3));
  surfaceGeometry.computeBoundingSphere();

  return {
    surfaceGeometry,
    borderPositions: new Float32Array(borderPts),
  };
}

function createStarfield(): THREE.Points {
  const starCount = 1800;
  const positions = new Float32Array(starCount * 3);
  const colors = new Float32Array(starCount * 3);
  const palette = [
    new THREE.Color('#c8cfd6'),
    new THREE.Color('#a8b3bd'),
    new THREE.Color('#d2cbb8'),
    new THREE.Color('#95a3b0'),
  ];

  // Deterministic LCG for understated, non-distracting backdrop
  let seed = 20260417;
  const rand = () => {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 0xffffffff;
  };

  for (let i = 0; i < starCount; i++) {
    const u = rand();
    const v = rand();
    const theta = 2 * Math.PI * u;
    const phi = Math.acos(2 * v - 1);
    const radius = 26 + rand() * 34;

    positions[i * 3] = radius * Math.sin(phi) * Math.cos(theta);
    positions[i * 3 + 1] = radius * Math.cos(phi);
    positions[i * 3 + 2] = radius * Math.sin(phi) * Math.sin(theta);

    const baseColor = palette[Math.floor(rand() * palette.length)];
    const brightness = 0.2 + Math.pow(rand(), 2.2) * 0.45;
    colors[i * 3] = baseColor.r * brightness;
    colors[i * 3 + 1] = baseColor.g * brightness;
    colors[i * 3 + 2] = baseColor.b * brightness;
  }

  const geom = new THREE.BufferGeometry();
  geom.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  geom.setAttribute('color', new THREE.BufferAttribute(colors, 3));

  const mat = new THREE.PointsMaterial({
    size: 0.11,
    sizeAttenuation: true,
    vertexColors: true,
    transparent: true,
    opacity: 0.55,
    depthWrite: false,
  });

  return new THREE.Points(geom, mat);
}

function createGraticule(): THREE.LineSegments {
  const pts: number[] = [];
  const p1 = new THREE.Vector3();
  const p2 = new THREE.Vector3();

  // Parallels every 15 degrees
  for (let lat = -75; lat <= 75; lat += 15) {
    const stepLon = 4;
    for (let lon = -180; lon < 180; lon += stepLon) {
      latLonToVec3(lat, lon, GRATICULE_RADIUS, p1);
      latLonToVec3(lat, lon + stepLon, GRATICULE_RADIUS, p2);
      pts.push(p1.x, p1.y, p1.z, p2.x, p2.y, p2.z);
    }
  }

  // Meridians every 15 degrees
  for (let lon = -180; lon < 180; lon += 15) {
    const stepLat = 4;
    for (let lat = -84; lat < 84; lat += stepLat) {
      latLonToVec3(lat, lon, GRATICULE_RADIUS, p1);
      latLonToVec3(lat + stepLat, lon, GRATICULE_RADIUS, p2);
      pts.push(p1.x, p1.y, p1.z, p2.x, p2.y, p2.z);
    }
  }

  const geom = new THREE.BufferGeometry();
  geom.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3));
  const mat = new THREE.LineBasicMaterial({
    color: 0x5c7285,
    transparent: true,
    opacity: 0.16,
    depthWrite: false,
  });

  return new THREE.LineSegments(geom, mat);
}

function createAtmosphereMeshes(): { outerHalo: THREE.Mesh; innerRim: THREE.Mesh } {
  const outerGeom = new THREE.SphereGeometry(OUTER_ATMO_RADIUS, 72, 48);
  const outerMat = new THREE.ShaderMaterial({
    uniforms: {
      uColorInner: { value: new THREE.Color('#6a8296') },
      uColorOuter: { value: new THREE.Color('#273747') },
    },
    vertexShader: `
      varying vec3 vNormal;
      varying vec3 vViewDir;
      void main() {
        vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
        vNormal = normalize(normalMatrix * normal);
        vViewDir = normalize(-mvPosition.xyz);
        gl_Position = projectionMatrix * mvPosition;
      }
    `,
    fragmentShader: `
      uniform vec3 uColorInner;
      uniform vec3 uColorOuter;
      varying vec3 vNormal;
      varying vec3 vViewDir;
      void main() {
        float ndv = clamp(-dot(normalize(vNormal), normalize(vViewDir)), 0.0, 1.0);
        float glow = pow(ndv * 1.45, 3.2) * 0.34;
        vec3 col = mix(uColorOuter, uColorInner, clamp(ndv * 1.8, 0.0, 1.0));
        gl_FragColor = vec4(col, clamp(glow, 0.0, 0.42));
      }
    `,
    side: THREE.BackSide,
    blending: THREE.AdditiveBlending,
    transparent: true,
    depthWrite: false,
  });
  const outerHalo = new THREE.Mesh(outerGeom, outerMat);

  const innerGeom = new THREE.SphereGeometry(INNER_ATMO_RADIUS, 72, 48);
  const innerMat = new THREE.ShaderMaterial({
    uniforms: {
      uColor: { value: new THREE.Color('#8da2b5') },
    },
    vertexShader: `
      varying vec3 vNormal;
      varying vec3 vViewDir;
      void main() {
        vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
        vNormal = normalize(normalMatrix * normal);
        vViewDir = normalize(-mvPosition.xyz);
        gl_Position = projectionMatrix * mvPosition;
      }
    `,
    fragmentShader: `
      uniform vec3 uColor;
      varying vec3 vNormal;
      varying vec3 vViewDir;
      void main() {
        float rim = 1.0 - max(dot(normalize(vNormal), normalize(vViewDir)), 0.0);
        float alpha = pow(rim, 4.8) * 0.22;
        gl_FragColor = vec4(uColor, alpha);
      }
    `,
    side: THREE.FrontSide,
    blending: THREE.AdditiveBlending,
    transparent: true,
    depthWrite: false,
  });
  const innerRim = new THREE.Mesh(innerGeom, innerMat);

  return { outerHalo, innerRim };
}

// Pre-allocated scratch/constant THREE.Color objects (eliminates per-nation GC spikes on recolor!)
const COLOR_ANTARCTICA = new THREE.Color('#4a545e');
const COLOR_UNINHABITED = new THREE.Color('#3a4249');
const COLOR_BLACK = new THREE.Color('#000000');
const COLOR_SELECTED_TINT = new THREE.Color('#ebe2c9');
const COLOR_SELECTED_EMISSIVE = new THREE.Color('#9c8652');
const COLOR_HOVERED_TINT = new THREE.Color('#e6dfd0');
const COLOR_HOVERED_EMISSIVE = new THREE.Color('#c8ba94');
const SCRATCH_FILL_COLOR = new THREE.Color();
const SCRATCH_EMISSIVE_COLOR = new THREE.Color();

function computeNationVisualColorInto(
  isoNum: string,
  nation: Nation | undefined,
  player: Nation | undefined,
  mapMode: MapMode,
  isPlayer: boolean,
  warEnemies: Set<string>,
  controllerNation: Nation | undefined,
  outColor: THREE.Color,
  outEmissive: THREE.Color
): number {
  if (!nation) {
    outColor.copy(isoNum === '010' ? COLOR_ANTARCTICA : COLOR_UNINHABITED);
    outEmissive.copy(COLOR_BLACK);
    return 0;
  }

  const tint = resolveHoi4NationTint(isoNum, nation, player, mapMode, isPlayer, warEnemies, controllerNation);
  outColor.setRGB(tint.fill.r / 255, tint.fill.g / 255, tint.fill.b / 255);
  outEmissive.copy(outColor);

  if (isPlayer) {
    return 0.14;
  }
  if (tint.isAtWar) {
    return 0.2;
  }
  return 0.06;
}

function computeCountryColorSig(
  isoNum: string,
  nation: Nation | undefined,
  player: Nation | undefined,
  mapMode: MapMode,
  isPlayer: boolean,
  isWarEnemy: boolean,
  controllerIso: string,
  playerSanctions: Set<string>,
  playerAlliances: Set<string>
): string {
  if (!nation) {
    return isoNum === '010' ? 'none:ant' : 'none:un';
  }
  const flags = (isPlayer ? 1 : 0) | (isWarEnemy ? 2 : 0);
  switch (mapMode) {
    case 'political': {
      const ctrlIsPlayer = player && controllerIso === player.isoNum ? 1 : 0;
      return `p|${controllerIso}|${flags}|${ctrlIsPlayer}`;
    }
    case 'gdp': {
      const gdpPerCap = Math.round((nation.gdpB * 1000) / Math.max(0.05, nation.populationM));
      return `g|${gdpPerCap}|${flags}`;
    }
    case 'energy':
      return `e|${Math.round(nation.energyReserveRatio * 200)}|${flags}`;
    case 'stability':
      return `s|${Math.round((nation.stabilityPct * 0.65 + (100 - nation.unrestPct) * 0.35) * 4)}|${flags}`;
    case 'diplomacy': {
      const sanctioned = playerSanctions.has(isoNum) ? 1 : 0;
      let allied = 0;
      if (playerAlliances.size > 0) {
        for (let i = 0; i < nation.alliances.length; i++) {
          if (playerAlliances.has(nation.alliances[i])) {
            allied = 1;
            break;
          }
        }
      }
      const rel = Math.round(player?.relations[isoNum] ?? 0);
      return `d|${flags}|${sanctioned}|${allied}|${rel}`;
    }
    case 'inflation':
      return `i|${Math.round(nation.inflationPct * 20)}|${flags}`;
  }
}

function applyCountryMaterialState(
  rec: CountryMeshRecord,
  isSelected: boolean,
  isHovered: boolean
): void {
  SCRATCH_FILL_COLOR.copy(rec.baseColor);
  SCRATCH_EMISSIVE_COLOR.copy(rec.baseEmissive);
  let finalIntensity = rec.baseIntensity;

  if (isSelected) {
    SCRATCH_FILL_COLOR.lerp(COLOR_SELECTED_TINT, 0.16);
    SCRATCH_EMISSIVE_COLOR.copy(COLOR_SELECTED_EMISSIVE);
    finalIntensity = Math.max(finalIntensity, 0.22);
  }

  if (isHovered) {
    SCRATCH_FILL_COLOR.lerp(COLOR_HOVERED_TINT, 0.15);
    SCRATCH_EMISSIVE_COLOR.lerp(COLOR_HOVERED_EMISSIVE, 0.35);
    finalIntensity = Math.min(0.38, finalIntensity + 0.12);
  }

  rec.mesh.material.color.copy(SCRATCH_FILL_COLOR);
  rec.mesh.material.emissive.copy(SCRATCH_EMISSIVE_COLOR);
  rec.mesh.material.emissiveIntensity = finalIntensity;
  rec.appliedSelected = isSelected;
  rec.appliedHovered = isHovered;
}

function disposeObjectTree(root: THREE.Object3D): void {
  const disposedGeoms = new Set<THREE.BufferGeometry>();
  const disposedMats = new Set<THREE.Material>();
  root.traverse((obj) => {
    const anyObj = obj as {
      geometry?: THREE.BufferGeometry;
      material?: THREE.Material | THREE.Material[];
    };
    if (anyObj.geometry && !disposedGeoms.has(anyObj.geometry)) {
      disposedGeoms.add(anyObj.geometry);
      anyObj.geometry.dispose();
    }
    if (anyObj.material) {
      if (Array.isArray(anyObj.material)) {
        for (let i = 0; i < anyObj.material.length; i++) {
          const m = anyObj.material[i];
          if (!disposedMats.has(m)) {
            disposedMats.add(m);
            m.dispose();
          }
        }
      } else if (!disposedMats.has(anyObj.material)) {
        disposedMats.add(anyObj.material);
        anyObj.material.dispose();
      }
    }
  });
}

function buildArcCurve(
  fromLat: number,
  fromLon: number,
  toLat: number,
  toLon: number,
  surfaceRadius: number,
  altitudeBonus = 0
): THREE.QuadraticBezierCurve3 {
  const start = latLonToVec3(fromLat, fromLon, surfaceRadius);
  const end = latLonToVec3(toLat, toLon, surfaceRadius);
  const chord = start.distanceTo(end);

  const mid = start.clone().add(end);
  if (mid.lengthSq() < 1e-4) {
    // Antipodal fallback: lift cleanly over the North Pole
    mid.set(0, 1, 0);
  }
  const apexHeight = surfaceRadius + Math.min(1.15, 0.14 + chord * 0.26) + altitudeBonus;
  mid.normalize().multiplyScalar(apexHeight);

  return new THREE.QuadraticBezierCurve3(start, mid, end);
}

function createSurfaceRing(
  lat: number,
  lon: number,
  innerRadius: number,
  outerRadius: number,
  colorHex: string,
  opacity: number,
  altitude = 2.018
): { mesh: THREE.Mesh; material: THREE.MeshBasicMaterial } {
  const geom = new THREE.RingGeometry(innerRadius, outerRadius, 28);
  const mat = new THREE.MeshBasicMaterial({
    color: colorHex,
    transparent: true,
    opacity,
    side: THREE.DoubleSide,
    depthWrite: false,
  });
  const mesh = new THREE.Mesh(geom, mat);
  const pos = latLonToVec3(lat, lon, altitude, SCRATCH_RING_POS);
  mesh.position.copy(pos);
  // Orient ring tangent to globe surface (+Z of RingGeometry aligned with outward normal)
  SCRATCH_RING_LOOK.copy(pos).multiplyScalar(2);
  mesh.lookAt(SCRATCH_RING_LOOK);
  return { mesh, material: mat };
}

const Globe3DInner: React.FC<Globe3DProps> = ({
  nations,
  playerNationIso,
  selectedNationIso,
  mapMode,
  activeWars,
  focusTarget,
  autoRotate = false,
  graphicsSettings,
  onFpsUpdate,
  onSelectNation,
  onHoverNation,
}) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const resolvedGraphics: GlobeGraphicsSettings = graphicsSettings ?? DEFAULT_GLOBE_GRAPHICS;

  // Refs for latest callbacks and props used inside animation/event closures
  const onSelectRef = useRef(onSelectNation);
  const onHoverRef = useRef(onHoverNation);
  const onFpsUpdateRef = useRef(onFpsUpdate);
  const nationsRef = useRef(nations);
  const playerIsoRef = useRef(playerNationIso);
  const selectedIsoRef = useRef(selectedNationIso);
  const mapModeRef = useRef(mapMode);
  const activeWarsRef = useRef(activeWars);
  const autoRotateRef = useRef(autoRotate);
  const graphicsRef = useRef<GlobeGraphicsSettings>(resolvedGraphics);

  onSelectRef.current = onSelectNation;
  onHoverRef.current = onHoverNation;
  onFpsUpdateRef.current = onFpsUpdate;
  nationsRef.current = nations;
  playerIsoRef.current = playerNationIso;
  selectedIsoRef.current = selectedNationIso;
  mapModeRef.current = mapMode;
  activeWarsRef.current = activeWars;
  autoRotateRef.current = autoRotate;
  graphicsRef.current = resolvedGraphics;

  // Imperative Three.js refs
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const controlsRef = useRef<OrbitControls | null>(null);
  const outerHaloRef = useRef<THREE.Mesh | null>(null);
  const countryRecordsRef = useRef<Map<string, CountryMeshRecord>>(new Map());
  const countryMeshesRef = useRef<THREE.Mesh[]>([]);
  const overlayGroupRef = useRef<THREE.Group | null>(null);
  const selectedBorderRef = useRef<THREE.LineSegments | null>(null);
  const playerBorderRef = useRef<THREE.LineSegments | null>(null);
  const lastPlayerOutlineIsoRef = useRef<string | null>(null);
  const lastSelectedOutlineIsoRef = useRef<string | null>(null);

  const hoveredIsoRef = useRef<string | null>(null);
  const warPulseRecordsRef = useRef<CountryMeshRecord[]>([]);
  const warEnemiesSetRef = useRef<Set<string>>(new Set());
  const playerSanctionsSetRef = useRef<Set<string>>(new Set());
  const playerAlliancesSetRef = useRef<Set<string>>(new Set());
  const pulseDotsRef = useRef<AnimatedPulseDot[]>([]);
  const pulsingItemsRef = useRef<PulsingOverlayItem[]>([]);
  const overlaysDirtyForReducedRef = useRef<boolean>(true);
  const cameraTweenRef = useRef<CameraTween | null>(null);
  const lastFocusNonceRef = useRef<number | null>(null);

  // O(1) hover material delta update (updates ONLY previous & next hovered country — zero 177-mesh scan!)
  const applyHoverDeltaRef = useRef<(prevIso: string | null, nextIso: string | null) => void>(() => {});
  applyHoverDeltaRef.current = (prevIso: string | null, nextIso: string | null) => {
    const records = countryRecordsRef.current;
    const curSelectedIso = selectedIsoRef.current;
    if (prevIso) {
      const prevRec = records.get(prevIso);
      if (prevRec) {
        applyCountryMaterialState(prevRec, prevIso === curSelectedIso, false);
      }
    }
    if (nextIso) {
      const nextRec = records.get(nextIso);
      if (nextRec) {
        applyCountryMaterialState(nextRec, nextIso === curSelectedIso, true);
      }
    }
  };

  // Recolor country materials incrementally (skips unchanged countries via per-country signature cache)
  const applyCountryColorsRef = useRef<() => void>(() => {});
  applyCountryColorsRef.current = () => {
    const records = countryRecordsRef.current;
    if (records.size === 0) return;

    const curNations = nationsRef.current;
    const curPlayerIso = playerIsoRef.current;
    const curSelectedIso = selectedIsoRef.current;
    const curHoveredIso = hoveredIsoRef.current;
    const curMode = mapModeRef.current;
    const curWars = activeWarsRef.current;
    const player = curNations[curPlayerIso];

    const warEnemies = warEnemiesSetRef.current;
    warEnemies.clear();
    if (player) {
      for (let i = 0; i < player.atWarWith.length; i++) {
        warEnemies.add(player.atWarWith[i]);
      }
    }
    for (let i = 0; i < curWars.length; i++) {
      const w = curWars[i];
      if (w.attackerIso === curPlayerIso) warEnemies.add(w.defenderIso);
      if (w.defenderIso === curPlayerIso) warEnemies.add(w.attackerIso);
    }

    const playerSanctions = playerSanctionsSetRef.current;
    const playerAlliances = playerAlliancesSetRef.current;
    if (curMode === 'diplomacy') {
      playerSanctions.clear();
      playerAlliances.clear();
      if (player) {
        for (let i = 0; i < player.sanctionsAgainst.length; i++) {
          playerSanctions.add(player.sanctionsAgainst[i]);
        }
        for (let i = 0; i < player.sanctionedBy.length; i++) {
          playerSanctions.add(player.sanctionedBy[i]);
        }
        for (let i = 0; i < player.alliances.length; i++) {
          playerAlliances.add(player.alliances[i]);
        }
      }
    }

    const pulsingWarRecords = warPulseRecordsRef.current;
    pulsingWarRecords.length = 0;

    records.forEach((rec, isoNum) => {
      const nation = curNations[isoNum];
      const isPlayer = isoNum === curPlayerIso;
      const isSelected = isoNum === curSelectedIso;
      const isHovered = isoNum === curHoveredIso;
      const isWarEnemy = warEnemies.has(isoNum);
      const controllerIso = nation?.controllerIso ?? '';

      const nextSig = computeCountryColorSig(
        isoNum,
        nation,
        player,
        curMode,
        isPlayer,
        isWarEnemy,
        controllerIso,
        playerSanctions,
        playerAlliances
      );

      if (nextSig !== rec.colorSig) {
        rec.baseIntensity = computeNationVisualColorInto(
          isoNum,
          nation,
          player,
          curMode,
          isPlayer,
          warEnemies,
          controllerIso ? curNations[controllerIso] : undefined,
          rec.baseColor,
          rec.baseEmissive
        );
        rec.colorSig = nextSig;
        applyCountryMaterialState(rec, isSelected, isHovered);
      } else if (rec.appliedSelected !== isSelected || rec.appliedHovered !== isHovered) {
        applyCountryMaterialState(rec, isSelected, isHovered);
      }

      if (curMode === 'diplomacy' && isWarEnemy) {
        pulsingWarRecords.push(rec);
      }
    });

    if (pulsingWarRecords.length > 0) {
      overlaysDirtyForReducedRef.current = true;
    }

    // Update crisp highlighted outlines only when player/selected target actually changes
    const updateOutline = (
      lineObj: THREE.LineSegments | null,
      targetIso: string | null,
      scaleFactor: number
    ) => {
      if (!lineObj) return;
      if (!targetIso) {
        lineObj.visible = false;
        return;
      }
      const rec = records.get(targetIso);
      if (!rec || rec.borderPositions.length === 0) {
        lineObj.visible = false;
        return;
      }
      const scaled = new Float32Array(rec.borderPositions.length);
      for (let i = 0; i < rec.borderPositions.length; i++) {
        scaled[i] = rec.borderPositions[i] * scaleFactor;
      }
      const oldGeom = lineObj.geometry;
      const nextGeom = new THREE.BufferGeometry();
      nextGeom.setAttribute('position', new THREE.BufferAttribute(scaled, 3));
      lineObj.geometry = nextGeom;
      oldGeom.dispose();
      lineObj.visible = true;
    };

    const nextPlayerTarget = curPlayerIso || null;
    if (nextPlayerTarget !== lastPlayerOutlineIsoRef.current) {
      lastPlayerOutlineIsoRef.current = nextPlayerTarget;
      const playerScale = (HIGHLIGHT_BORDER_RADIUS - 0.0012) / BORDER_RADIUS;
      updateOutline(playerBorderRef.current, nextPlayerTarget, playerScale);
    }

    const nextSelectedTarget =
      curSelectedIso && curSelectedIso !== curPlayerIso ? curSelectedIso : null;
    if (nextSelectedTarget !== lastSelectedOutlineIsoRef.current) {
      lastSelectedOutlineIsoRef.current = nextSelectedTarget;
      const selectedScale = HIGHLIGHT_BORDER_RADIUS / BORDER_RADIUS;
      updateOutline(selectedBorderRef.current, nextSelectedTarget, selectedScale);
    }
  };

  // Structural fingerprint for 3D overlays so daily ticks don't needlessly rebuild meshes
  const overlayFingerprint = useMemo(() => {
    const player = nations[playerNationIso];
    let plantsPart = '';
    if (player && player.powerPlants.length > 0) {
      const parts: string[] = [];
      for (let i = 0; i < player.powerPlants.length; i++) {
        const p = player.powerPlants[i];
        parts.push(
          `${p.id}:${p.type}:${p.lat.toFixed(2)}:${p.lon.toFixed(2)}:${p.buildDaysLeft > 0 ? 1 : 0}`
        );
      }
      plantsPart = parts.join('|');
    }
    const tradePart = player ? player.tradePartners.join(',') : '';
    const energyPart = player ? player.energyPartners.join(',') : '';
    let warsPart = '';
    if (activeWars.length > 0) {
      const wParts: string[] = [];
      for (let i = 0; i < activeWars.length; i++) {
        const w = activeWars[i];
        wParts.push(`${w.attackerIso}-${w.defenderIso}`);
      }
      warsPart = wParts.join('|');
    }
    const unrestIsos: string[] = [];
    for (const iso in nations) {
      if (nations[iso].unrestPct > 58) {
        unrestIsos.push(iso);
      }
    }
    unrestIsos.sort();

    return `${playerNationIso}#${plantsPart}#${tradePart}#${energyPart}#${warsPart}#${unrestIsos.join(',')}`;
  }, [nations, playerNationIso, activeWars]);

  // One-time Three.js scene initialization & geometry construction
  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const width = container.clientWidth || window.innerWidth;
    const height = container.clientHeight || window.innerHeight;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color('#0f1419');
    sceneRef.current = scene;

    const camera = new THREE.PerspectiveCamera(42, width / height, 0.1, 160);
    // Default view framed cleanly on Europe / Mediterranean
    const initialFocus = latLonToVec3(36, 12, 4.75);
    camera.position.copy(initialFocus);
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({
      antialias: graphicsRef.current.quality !== 'performance',
      alpha: false,
      powerPreference: 'high-performance',
    });
    renderer.setPixelRatio(computeGlobeDpr(graphicsRef.current));
    renderer.setSize(width, height);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.12;
    renderer.domElement.style.display = 'block';
    renderer.domElement.style.width = '100%';
    renderer.domElement.style.height = '100%';
    container.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.06;
    controls.enablePan = false;
    controls.minDistance = 2.65;
    controls.maxDistance = 7.2;
    controls.rotateSpeed = 0.55;
    controls.zoomSpeed = 0.85;
    controls.autoRotate = Boolean(autoRotateRef.current);
    controls.autoRotateSpeed = 0.42;
    controlsRef.current = controls;

    // Cancel camera focus tween immediately if the user drags or scrolls
    const handleControlsStart = () => {
      cameraTweenRef.current = null;
    };
    controls.addEventListener('start', handleControlsStart);

    // Lighting rig: sober warm cartographic key + matte cool fill (no neon blue rim!)
    const ambientLight = new THREE.AmbientLight(0xc2cbd4, 0.82);
    scene.add(ambientLight);

    const hemiLight = new THREE.HemisphereLight(0xdbe2e8, 0x1a222b, 0.52);
    scene.add(hemiLight);

    const keyLight = new THREE.DirectionalLight(0xf6efe0, 1.18);
    keyLight.position.set(7.5, 4.8, 6.2);
    scene.add(keyLight);

    const rimLight = new THREE.DirectionalLight(0x6d8499, 0.34);
    rimLight.position.set(-7.0, -3.5, -5.5);
    scene.add(rimLight);

    // Starfield
    const stars = createStarfield();
    scene.add(stars);

    // Matte HOI4 Naval Ocean Sphere (R = 2.0)
    const oceanGeom = new THREE.SphereGeometry(OCEAN_RADIUS, 96, 64);
    const oceanMat = new THREE.MeshPhongMaterial({
      color: 0x1b2b3a,
      emissive: 0x091119,
      specular: 0x263d50,
      shininess: 10,
    });
    const oceanMesh = new THREE.Mesh(oceanGeom, oceanMat);
    scene.add(oceanMesh);

    // Graticule (R = 2.003)
    const graticule = createGraticule();
    scene.add(graticule);

    // Atmospheric Fresnel Glow (R = 2.20 outer halo + R = 2.02 inner sheen)
    const { outerHalo, innerRim } = createAtmosphereMeshes();
    outerHalo.visible = graphicsRef.current.quality !== 'performance';
    outerHaloRef.current = outerHalo;
    scene.add(outerHalo);
    scene.add(innerRim);

    // Load offline ~177 world country polygons and build meshes + single merged border geometry
    const worldFeatures = loadWorldGeography();
    const countriesGroup = new THREE.Group();
    const recordsMap = new Map<string, CountryMeshRecord>();
    const pickableMeshes: THREE.Mesh[] = [];
    const allBorderChunks: Float32Array[] = [];
    let totalBorderFloats = 0;

    for (const feature of worldFeatures) {
      const { surfaceGeometry, borderPositions } = buildCountryGeometries(feature);
      const material = new THREE.MeshPhongMaterial({
        color: 0x5c625a,
        emissive: 0x0c1014,
        emissiveIntensity: 0.06,
        specular: 0x1c242b,
        shininess: 6,
        side: THREE.DoubleSide,
        flatShading: false,
      });

      const mesh = new THREE.Mesh(surfaceGeometry, material);
      mesh.userData = { isoNum: feature.isoNum };
      countriesGroup.add(mesh);

      recordsMap.set(feature.isoNum, {
        isoNum: feature.isoNum,
        mesh,
        borderPositions,
        baseColor: new THREE.Color(0x5c625a),
        baseEmissive: new THREE.Color(0x0c1014),
        baseIntensity: 0.06,
        colorSig: '',
        appliedSelected: false,
        appliedHovered: false,
      });
      pickableMeshes.push(mesh);

      if (borderPositions.length > 0) {
        allBorderChunks.push(borderPositions);
        totalBorderFloats += borderPositions.length;
      }
    }

    scene.add(countriesGroup);
    countryRecordsRef.current = recordsMap;
    countryMeshesRef.current = pickableMeshes;

    // Merged crisp borders at R = 2.013 (1 draw call for all borders!)
    const mergedBorders = new Float32Array(totalBorderFloats);
    let offset = 0;
    for (const chunk of allBorderChunks) {
      mergedBorders.set(chunk, offset);
      offset += chunk.length;
    }
    const bordersGeom = new THREE.BufferGeometry();
    bordersGeom.setAttribute('position', new THREE.BufferAttribute(mergedBorders, 3));
    const bordersMat = new THREE.LineBasicMaterial({
      color: 0x13171d,
      transparent: true,
      opacity: 0.78,
      depthWrite: false,
    });
    const bordersLines = new THREE.LineSegments(bordersGeom, bordersMat);
    scene.add(bordersLines);

    // Dedicated highlight border lines for player (antique brass) & selected nation (ivory gold)
    const playerBorder = new THREE.LineSegments(
      new THREE.BufferGeometry(),
      new THREE.LineBasicMaterial({
        color: HOI4_MAP_COLORS.borderPlayer,
        transparent: true,
        opacity: 0.92,
        depthWrite: false,
      })
    );
    playerBorder.visible = false;
    scene.add(playerBorder);
    playerBorderRef.current = playerBorder;

    const selectedBorder = new THREE.LineSegments(
      new THREE.BufferGeometry(),
      new THREE.LineBasicMaterial({
        color: HOI4_MAP_COLORS.borderSelected,
        transparent: true,
        opacity: 0.92,
        depthWrite: false,
      })
    );
    selectedBorder.visible = false;
    scene.add(selectedBorder);
    selectedBorderRef.current = selectedBorder;

    // Dedicated group for dynamic 3D overlays (plants, trade/energy arcs, war & unrest beacons)
    const overlayGroup = new THREE.Group();
    scene.add(overlayGroup);
    overlayGroupRef.current = overlayGroup;

    // Apply initial nation colors right away
    applyCountryColorsRef.current();

    // Pointer interaction: click vs drag + analytical-sphere-accelerated throttled hover raycast
    const raycaster = new THREE.Raycaster();
    const pointerNDC = new THREE.Vector2();
    const raycastHits: THREE.Intersection[] = [];
    const hoverScreenPos = { x: 0, y: 0 };
    let isPointerDown = false;
    let pointerDownX = 0;
    let pointerDownY = 0;
    let pointerButton = 0;
    let lastHoverCheck = 0;

    const domEl = renderer.domElement;
    domEl.style.cursor = 'grab';
    let cachedRect = domEl.getBoundingClientRect();

    const refreshRect = () => {
      cachedRect = domEl.getBoundingClientRect();
    };

    const raycastCountry = (clientX: number, clientY: number): string | null => {
      if (cachedRect.width <= 0 || cachedRect.height <= 0) {
        refreshRect();
        if (cachedRect.width <= 0 || cachedRect.height <= 0) return null;
      }

      pointerNDC.x = ((clientX - cachedRect.left) / cachedRect.width) * 2 - 1;
      pointerNDC.y = -((clientY - cachedRect.top) / cachedRect.height) * 2 + 1;

      raycaster.setFromCamera(pointerNDC, camera);

      // O(1) analytical globe sphere cull: skip all 177 country meshes when cursor is over space
      if (!raycaster.ray.intersectSphere(GLOBE_COUNTRY_SPHERE, SCRATCH_RAY_HIT)) {
        return null;
      }

      raycastHits.length = 0;
      raycaster.intersectObjects(countryMeshesRef.current, false, raycastHits);
      if (raycastHits.length === 0) return null;

      // Analytical front-hemisphere occlusion against ocean sphere (avoids raycasting 12,288 ocean triangles!)
      const oceanPt = raycaster.ray.intersectSphere(GLOBE_OCEAN_SPHERE, SCRATCH_OCEAN_HIT);
      if (oceanPt !== null) {
        const oceanDist = raycaster.ray.origin.distanceTo(oceanPt);
        if (oceanDist < raycastHits[0].distance - 0.025) {
          return null;
        }
      }

      const isoNum = raycastHits[0].object.userData?.isoNum;
      return typeof isoNum === 'string' ? isoNum : null;
    };

    const clearGlobeHover = () => {
      if (hoveredIsoRef.current !== null) {
        const prevHover = hoveredIsoRef.current;
        hoveredIsoRef.current = null;
        applyHoverDeltaRef.current(prevHover, null);
      }
      if (onHoverRef.current) {
        onHoverRef.current(null);
      }
    };

    const onPointerDown = (e: PointerEvent) => {
      isPointerDown = true;
      pointerButton = e.button;
      pointerDownX = e.clientX;
      pointerDownY = e.clientY;
      clearGlobeHover();
      domEl.style.cursor = 'grabbing';
    };

    const onPointerMove = (e: PointerEvent) => {
      if (isPointerDown) return;

      const now = performance.now();
      const quality = graphicsRef.current.quality;
      const hoverIntervalMs = quality === 'performance' ? 56 : quality === 'balanced' ? 40 : 28;
      if (now - lastHoverCheck < hoverIntervalMs) {
        // Still update screen coordinates smoothly if already hovering a country
        if (hoveredIsoRef.current && onHoverRef.current) {
          hoverScreenPos.x = e.clientX;
          hoverScreenPos.y = e.clientY;
          onHoverRef.current(hoveredIsoRef.current, hoverScreenPos);
        }
        return;
      }
      lastHoverCheck = now;

      const hitIso = raycastCountry(e.clientX, e.clientY);
      const prevHover = hoveredIsoRef.current;

      if (hitIso !== prevHover) {
        hoveredIsoRef.current = hitIso;
        applyHoverDeltaRef.current(prevHover, hitIso);
      }

      domEl.style.cursor = hitIso ? 'pointer' : 'grab';

      if (onHoverRef.current) {
        if (hitIso) {
          hoverScreenPos.x = e.clientX;
          hoverScreenPos.y = e.clientY;
          onHoverRef.current(hitIso, hoverScreenPos);
        } else if (prevHover !== null) {
          onHoverRef.current(null);
        }
      }
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!isPointerDown) return;
      isPointerDown = false;

      const dist = Math.hypot(e.clientX - pointerDownX, e.clientY - pointerDownY);
      if (pointerButton === 0 && dist < 6) {
        const hitIso = raycastCountry(e.clientX, e.clientY);
        if (hitIso) {
          onSelectRef.current(hitIso);
        }
      }

      domEl.style.cursor = hoveredIsoRef.current ? 'pointer' : 'grab';
    };

    const onPointerLeave = () => {
      isPointerDown = false;
      if (hoveredIsoRef.current !== null) {
        const prevHover = hoveredIsoRef.current;
        hoveredIsoRef.current = null;
        applyHoverDeltaRef.current(prevHover, null);
      }
      if (onHoverRef.current) {
        onHoverRef.current(null);
      }
      domEl.style.cursor = 'grab';
    };

    const onWheel = () => {
      clearGlobeHover();
    };

    domEl.addEventListener('pointerenter', refreshRect);
    domEl.addEventListener('pointerdown', onPointerDown);
    domEl.addEventListener('pointermove', onPointerMove);
    domEl.addEventListener('pointerup', onPointerUp);
    domEl.addEventListener('pointerleave', onPointerLeave);
    domEl.addEventListener('wheel', onWheel, { passive: true });
    window.addEventListener('resize', refreshRect, { passive: true });

    // ResizeObserver for crisp responsive viewport
    const resizeObserver = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const w = Math.max(1, Math.floor(entry.contentRect.width));
      const h = Math.max(1, Math.floor(entry.contentRect.height));
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
      refreshRect();
    });
    resizeObserver.observe(container);

    // Animation loop with clamped delta-time, zero per-frame allocations & rolling 500ms FPS meter
    let animFrameId = 0;
    let lastFrameMs = performance.now();
    let animTimeSec = 0;
    let fpsFrameCount = 0;
    let fpsWindowStart = lastFrameMs;
    let appliedReducedStatic = false;
    const tempQuat = new THREE.Quaternion();
    const tempDir = new THREE.Vector3();
    const tempPos = new THREE.Vector3();

    const animate = (nowMs: number) => {
      animFrameId = requestAnimationFrame(animate);
      const dt = Math.min(0.05, Math.max(0, (nowMs - lastFrameMs) * 0.001));
      lastFrameMs = nowMs;

      const gfx = graphicsRef.current;
      const reduced = gfx.reducedAnimations;

      // Rolling FPS measurement over 500ms windows
      const fpsCb = onFpsUpdateRef.current;
      if (gfx.showFps && fpsCb) {
        fpsFrameCount++;
        const elapsed = nowMs - fpsWindowStart;
        if (elapsed >= 500) {
          fpsCb(Math.round((fpsFrameCount * 1000) / elapsed));
          fpsFrameCount = 0;
          fpsWindowStart = nowMs;
        }
      } else {
        fpsFrameCount = 0;
        fpsWindowStart = nowMs;
      }

      if (!reduced) {
        animTimeSec += dt;
      }

      // Smooth spherical camera focus tween
      const tween = cameraTweenRef.current;
      if (tween) {
        const rawT = THREE.MathUtils.clamp((nowMs - tween.startTime) / tween.duration, 0, 1);
        const ease = 1 - Math.pow(1 - rawT, 3);
        tempQuat.copy(tween.startQuat).slerp(tween.endQuat, ease);
        const dist = THREE.MathUtils.lerp(tween.startDist, tween.endDist, ease);
        tempDir.set(0, 0, 1).applyQuaternion(tempQuat).normalize().multiplyScalar(dist);
        camera.position.copy(tempDir);
        camera.lookAt(0, 0, 0);
        if (rawT >= 1) {
          cameraTweenRef.current = null;
        }
      }

      if (reduced) {
        // Apply static resting state once when reducedAnimations is active (or after overlay rebuild)
        if (!appliedReducedStatic || overlaysDirtyForReducedRef.current) {
          const dots = pulseDotsRef.current;
          for (let i = 0; i < dots.length; i++) {
            dots[i].mesh.visible = false;
          }
          const pulsing = pulsingItemsRef.current;
          for (let i = 0; i < pulsing.length; i++) {
            const item = pulsing[i];
            item.object.scale.setScalar(item.baseScale);
            if (item.material && item.baseOpacity !== undefined) {
              item.material.opacity = item.baseOpacity * 0.85;
            }
          }
          const warRecords = warPulseRecordsRef.current;
          for (let i = 0; i < warRecords.length; i++) {
            warRecords[i].mesh.material.emissiveIntensity = 0.42;
          }
          appliedReducedStatic = true;
          overlaysDirtyForReducedRef.current = false;
        }
      } else {
        appliedReducedStatic = false;
        overlaysDirtyForReducedRef.current = false;

        // Delta-time starfield drift
        stars.rotation.y += dt * 0.006;

        // Animate trade/energy/war route pulse particles
        const dots = pulseDotsRef.current;
        for (let i = 0; i < dots.length; i++) {
          const d = dots[i];
          d.mesh.visible = true;
          const u = (animTimeSec * d.speed + d.offset) % 1;
          d.curve.getPoint(u, tempPos);
          d.mesh.position.copy(tempPos);
        }

        // Animate pulsing war/unrest/construction beacons
        const pulsing = pulsingItemsRef.current;
        for (let i = 0; i < pulsing.length; i++) {
          const item = pulsing[i];
          const wave = 0.5 + 0.5 * Math.sin(animTimeSec * item.speed + item.phase);
          const s = item.baseScale * (1 + wave * item.amp);
          item.object.scale.setScalar(s);
          if (item.material && item.baseOpacity !== undefined) {
            item.material.opacity = item.baseOpacity * (0.45 + 0.55 * (1 - wave * 0.65));
          }
        }

        // Pulsing crimson glow for belligerent nations in Diplomacy map mode
        const warRecords = warPulseRecordsRef.current;
        if (warRecords.length > 0) {
          const pulseIntensity = 0.34 + 0.28 * (0.5 + 0.5 * Math.sin(animTimeSec * 4.2));
          for (let i = 0; i < warRecords.length; i++) {
            warRecords[i].mesh.material.emissiveIntensity = pulseIntensity;
          }
        }
      }

      controls.update();
      renderer.render(scene, camera);
    };

    animFrameId = requestAnimationFrame(animate);

    return () => {
      cancelAnimationFrame(animFrameId);
      resizeObserver.disconnect();
      controls.removeEventListener('start', handleControlsStart);
      domEl.removeEventListener('pointerenter', refreshRect);
      domEl.removeEventListener('pointerdown', onPointerDown);
      domEl.removeEventListener('pointermove', onPointerMove);
      domEl.removeEventListener('pointerup', onPointerUp);
      domEl.removeEventListener('pointerleave', onPointerLeave);
      domEl.removeEventListener('wheel', onWheel);
      window.removeEventListener('resize', refreshRect);

      controls.dispose();
      disposeObjectTree(scene);
      renderer.dispose();
      if (domEl.parentNode === container) {
        container.removeChild(domEl);
      }

      countryRecordsRef.current.clear();
      countryMeshesRef.current = [];
      pulseDotsRef.current = [];
      pulsingItemsRef.current = [];
      warPulseRecordsRef.current = [];
      sceneRef.current = null;
      cameraRef.current = null;
      rendererRef.current = null;
      controlsRef.current = null;
      outerHaloRef.current = null;
      overlayGroupRef.current = null;
      playerBorderRef.current = null;
      selectedBorderRef.current = null;
      lastPlayerOutlineIsoRef.current = null;
      lastSelectedOutlineIsoRef.current = null;
    };
  }, []);

  // Sync pixel ratio & quality layer toggles live without recreating WebGL context
  useEffect(() => {
    const renderer = rendererRef.current;
    if (renderer) {
      renderer.setPixelRatio(computeGlobeDpr(resolvedGraphics));
    }
    if (outerHaloRef.current) {
      outerHaloRef.current.visible = resolvedGraphics.quality !== 'performance';
    }
  }, [resolvedGraphics.quality, resolvedGraphics.capDpr]);

  // Sync autoRotate toggle cleanly
  useEffect(() => {
    if (controlsRef.current) {
      controlsRef.current.autoRotate = Boolean(autoRotate);
    }
  }, [autoRotate]);

  // Smoothly recolor countries whenever state or mapMode changes
  useEffect(() => {
    applyCountryColorsRef.current();
  }, [nations, mapMode, playerNationIso, selectedNationIso, activeWars]);

  // Rebuild 3D living overlays only when structural elements change
  useEffect(() => {
    const group = overlayGroupRef.current;
    if (!group) return;

    // Dispose previous overlay children cleanly
    while (group.children.length > 0) {
      const child = group.children[0];
      group.remove(child);
      disposeObjectTree(child);
    }

    const nextPulseDots: AnimatedPulseDot[] = [];
    const nextPulsingItems: PulsingOverlayItem[] = [];

    const player = nations[playerNationIso];

    if (player) {
      // 0. Subtle antique-brass capital marker for the player nation
      const capNormal = latLonToVec3(player.lat, player.lon, 1, SCRATCH_OVERLAY_NORMAL).normalize();
      const capRing = createSurfaceRing(player.lat, player.lon, 0.015, 0.023, HOI4_MAP_COLORS.capitalGold, 0.78, 2.017);
      group.add(capRing.mesh);
      nextPulsingItems.push({
        object: capRing.mesh,
        baseScale: 1,
        amp: 0.25,
        speed: 2.0,
        phase: 0,
        material: capRing.material,
        baseOpacity: 0.78,
      });

      const capGem = new THREE.Mesh(
        new THREE.OctahedronGeometry(0.015, 0),
        new THREE.MeshBasicMaterial({ color: '#e8d8ad' })
      );
      capGem.position.copy(capNormal).multiplyScalar(2.038);
      group.add(capGem);

      // 1. Power Plant 3D Beacons on the player nation (shared geometries to cut GPU buffer count)
      const sharedPlantCapGeom = player.powerPlants.length > 0 ? new THREE.SphereGeometry(0.0105, 8, 8) : null;
      let sharedConstructRingGeom: THREE.RingGeometry | null = null;
      const usedCoords: Array<{ lat: number; lon: number }> = [];
      player.powerPlants.forEach((plant, idx) => {
        let pLat = plant.lat;
        let pLon = plant.lon;

        // Deterministic micro-offset if multiple plants occupy the exact same spot
        let collisions = 0;
        for (const prev of usedCoords) {
          if (Math.hypot(prev.lat - pLat, prev.lon - pLon) < 0.25) {
            collisions++;
          }
        }
        if (collisions > 0) {
          const angle = collisions * 2.39996;
          pLat += Math.sin(angle) * (0.35 + collisions * 0.14);
          pLon += Math.cos(angle) * (0.42 + collisions * 0.16);
        }
        usedCoords.push({ lat: pLat, lon: pLon });

        const blueprint = PLANT_BLUEPRINTS[plant.type];
        const plantColor = blueprint?.color ?? '#38bdf8';
        const underConstruction = plant.buildDaysLeft > 0;

        const normal = latLonToVec3(pLat, pLon, 1, SCRATCH_OVERLAY_NORMAL).normalize();
        const plantHolder = new THREE.Group();
        plantHolder.position.copy(normal).multiplyScalar(2.012);
        plantHolder.quaternion.setFromUnitVectors(UP_AXIS, normal);

        const height = underConstruction ? 0.044 : 0.056;
        const cylGeom = new THREE.CylinderGeometry(0.006, 0.011, height, 8);
        const cylMat = new THREE.MeshBasicMaterial({
          color: underConstruction ? '#f59e0b' : plantColor,
          wireframe: underConstruction,
          transparent: true,
          opacity: underConstruction ? 0.92 : 0.95,
        });
        const cylMesh = new THREE.Mesh(cylGeom, cylMat);
        cylMesh.position.y = height * 0.5;
        plantHolder.add(cylMesh);

        const capMat = new THREE.MeshBasicMaterial({
          color: underConstruction ? '#fbbf24' : plantColor,
        });
        const capMesh = new THREE.Mesh(sharedPlantCapGeom!, capMat);
        capMesh.position.y = height + 0.006;
        plantHolder.add(capMesh);

        if (underConstruction) {
          if (!sharedConstructRingGeom) {
            sharedConstructRingGeom = new THREE.RingGeometry(0.014, 0.022, 16);
          }
          const haloRing = new THREE.Mesh(
            sharedConstructRingGeom,
            new THREE.MeshBasicMaterial({
              color: '#f59e0b',
              side: THREE.DoubleSide,
              transparent: true,
              opacity: 0.85,
              depthWrite: false,
            })
          );
          haloRing.rotation.x = -Math.PI / 2;
          haloRing.position.y = 0.004;
          plantHolder.add(haloRing);

          nextPulsingItems.push({
            object: plantHolder,
            baseScale: 1,
            amp: 0.28,
            speed: 4.5,
            phase: idx * 0.7,
          });
        }

        group.add(plantHolder);
      });

      // 2. Trade & Energy Route Arcs (shared dot geometry & materials, safely deduplicated in disposeObjectTree)
      const sharedDotGeom = new THREE.SphereGeometry(0.01, 8, 8);
      const sharedTradeDotMat = new THREE.MeshBasicMaterial({ color: '#a8c2d4' });
      const sharedTradeLineMat = new THREE.LineBasicMaterial({
        color: HOI4_MAP_COLORS.tradeRoute,
        transparent: true,
        opacity: 0.38,
        depthWrite: false,
      });
      let tradeUsed = false;

      player.tradePartners.forEach((partnerIso, idx) => {
        const partner = nations[partnerIso];
        if (!partner || partnerIso === playerNationIso) return;
        tradeUsed = true;

        const curve = buildArcCurve(player.lat, player.lon, partner.lat, partner.lon, 2.015, 0);
        const pts = curve.getPoints(36);
        const lineGeom = new THREE.BufferGeometry().setFromPoints(pts);
        group.add(new THREE.Line(lineGeom, sharedTradeLineMat));

        const dot = new THREE.Mesh(sharedDotGeom, sharedTradeDotMat);
        group.add(dot);
        nextPulseDots.push({
          mesh: dot,
          curve,
          speed: 0.18 + (idx % 3) * 0.03,
          offset: (idx * 0.27) % 1,
        });
      });

      // 3. Energy Route Arcs (muted brass-amber curves)
      const sharedEnergyDotMat = new THREE.MeshBasicMaterial({ color: '#d9be82' });
      const sharedEnergyLineMat = new THREE.LineBasicMaterial({
        color: HOI4_MAP_COLORS.energyRoute,
        transparent: true,
        opacity: 0.52,
        depthWrite: false,
      });
      let energyUsed = false;

      player.energyPartners.forEach((partnerIso, idx) => {
        const partner = nations[partnerIso];
        if (!partner || partnerIso === playerNationIso) return;
        energyUsed = true;

        const curve = buildArcCurve(player.lat, player.lon, partner.lat, partner.lon, 2.015, 0.06);
        const pts = curve.getPoints(36);
        const lineGeom = new THREE.BufferGeometry().setFromPoints(pts);
        group.add(new THREE.Line(lineGeom, sharedEnergyLineMat));

        const dot = new THREE.Mesh(sharedDotGeom, sharedEnergyDotMat);
        group.add(dot);
        nextPulseDots.push({
          mesh: dot,
          curve,
          speed: 0.28 + (idx % 3) * 0.05,
          offset: (idx * 0.31 + 0.5) % 1,
        });
      });

      if (!tradeUsed) {
        sharedTradeDotMat.dispose();
        sharedTradeLineMat.dispose();
      }
      if (!energyUsed) {
        sharedEnergyDotMat.dispose();
        sharedEnergyLineMat.dispose();
      }
      if (!tradeUsed && !energyUsed) {
        sharedDotGeom.dispose();
      }
    }

    // 4. Conflict Beacons & War Arcs for activeWars
    const warBeaconIsos = new Set<string>();
    const sharedWarDotGeom = activeWars.length > 0 ? new THREE.SphereGeometry(0.012, 8, 8) : null;
    const sharedWarDotMat = activeWars.length > 0 ? new THREE.MeshBasicMaterial({ color: '#d47874' }) : null;
    const sharedWarLineMat =
      activeWars.length > 0
        ? new THREE.LineBasicMaterial({
            color: HOI4_MAP_COLORS.warRoute,
            transparent: true,
            opacity: 0.68,
            depthWrite: false,
          })
        : null;
    let warArcUsed = false;

    activeWars.forEach((war, idx) => {
      const attacker = nations[war.attackerIso];
      const defender = nations[war.defenderIso];
      if (attacker) warBeaconIsos.add(attacker.isoNum);
      if (defender) warBeaconIsos.add(defender.isoNum);

      if (attacker && defender && sharedWarDotGeom && sharedWarDotMat && sharedWarLineMat) {
        warArcUsed = true;
        const curve = buildArcCurve(attacker.lat, attacker.lon, defender.lat, defender.lon, 2.016, 0.1);
        const pts = curve.getPoints(36);
        const warLineGeom = new THREE.BufferGeometry().setFromPoints(pts);
        group.add(new THREE.Line(warLineGeom, sharedWarLineMat));

        const warDot = new THREE.Mesh(sharedWarDotGeom, sharedWarDotMat);
        group.add(warDot);
        nextPulseDots.push({
          mesh: warDot,
          curve,
          speed: 0.42,
          offset: (idx * 0.37) % 1,
        });
      }
    });

    if (!warArcUsed) {
      sharedWarDotGeom?.dispose();
      sharedWarDotMat?.dispose();
      sharedWarLineMat?.dispose();
    }

    let warBeaconIdx = 0;
    warBeaconIsos.forEach((isoNum) => {
      const n = nations[isoNum];
      if (!n) return;

      const outerRing = createSurfaceRing(n.lat, n.lon, 0.022, 0.034, '#b84b4b', 0.82, 2.021);
      const innerRing = createSurfaceRing(n.lat, n.lon, 0.008, 0.015, '#c96b68', 0.88, 2.022);
      group.add(outerRing.mesh, innerRing.mesh);

      nextPulsingItems.push({
        object: outerRing.mesh,
        baseScale: 1,
        amp: 0.78,
        speed: 4.8,
        phase: warBeaconIdx * 0.9,
        material: outerRing.material,
        baseOpacity: 0.92,
      });
      nextPulsingItems.push({
        object: innerRing.mesh,
        baseScale: 1,
        amp: 0.3,
        speed: 4.8,
        phase: warBeaconIdx * 0.9 + 1.2,
      });
      warBeaconIdx++;
    });

    // 5. Unrest Beacons (amber pulsing rings on nations with unrestPct > 58)
    let unrestIdx = 0;
    Object.values(nations).forEach((n) => {
      if (n.unrestPct <= 58 || warBeaconIsos.has(n.isoNum)) return;

      const ring = createSurfaceRing(n.lat, n.lon, 0.017, 0.026, HOI4_MAP_COLORS.unrestRing, 0.72, 2.019);
      group.add(ring.mesh);
      nextPulsingItems.push({
        object: ring.mesh,
        baseScale: 1,
        amp: 0.55,
        speed: 3.4,
        phase: unrestIdx * 0.65,
        material: ring.material,
        baseOpacity: 0.85,
      });
      unrestIdx++;
    });

    pulseDotsRef.current = nextPulseDots;
    pulsingItemsRef.current = nextPulsingItems;
    overlaysDirtyForReducedRef.current = true;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [overlayFingerprint]);

  // Smooth spherical camera slerp whenever focusTarget updates
  useEffect(() => {
    if (!focusTarget) return;
    if (lastFocusNonceRef.current === focusTarget.nonce) return;
    lastFocusNonceRef.current = focusTarget.nonce;

    const camera = cameraRef.current;
    if (!camera) return;

    const startVec = camera.position.clone();
    const startDist = Math.max(2.7, startVec.length());
    const startDir = startVec.normalize();
    const endDir = latLonToVec3(focusTarget.lat, focusTarget.lon, 1).normalize();

    const makeDirQuat = (dir: THREE.Vector3): THREE.Quaternion => {
      const q = new THREE.Quaternion();
      if (REF_AXIS_Z.dot(dir) < -0.9995) {
        q.setFromAxisAngle(UP_AXIS, Math.PI);
      } else {
        q.setFromUnitVectors(REF_AXIS_Z, dir);
      }
      return q;
    };

    const startQuat = makeDirQuat(startDir);
    const endQuat = makeDirQuat(endDir);

    // Comfortable regional zoom distance without jolting the user if already zoomed in
    const targetDist = startDist > 4.4 ? 3.65 : THREE.MathUtils.clamp(startDist, 3.05, 4.15);

    cameraTweenRef.current = {
      startQuat,
      endQuat,
      startDist,
      endDist: targetDist,
      startTime: performance.now(),
      duration: 920,
    };
  }, [focusTarget]);

  return (
    <div
      ref={containerRef}
      className="globe-container"
      aria-label="Globo Geopolitico 3D Interattivo"
    />
  );
};

export const Globe3D = React.memo(Globe3DInner);
export default Globe3D;
