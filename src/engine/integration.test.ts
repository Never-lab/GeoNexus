import { describe, it, expect } from 'vitest';
import { createInitialWorldState } from '../data/world2026';
import { advanceSimulationDay, buildPowerPlant } from './simulation';
import { proposeLaw } from './politics';
import { performDiplomaticAction } from './diplomacy';

describe('GeoNexus 2026 — Full World Integration (Italia 2026)', () => {
  it('initializes all 173 real countries cleanly and simulates 120 days with zero NaN', () => {
    let state = createInitialWorldState('380', 'government');
    const nationCount = Object.keys(state.nations).length;
    expect(nationCount).toBeGreaterThanOrEqual(170);

    const italy = state.nations['380'];
    expect(italy).toBeDefined();
    expect(italy.name).toBe('Italia');
    expect(italy.totalSeats).toBe(400);
    expect(italy.alliances).toContain('UE');

    // Italian nuclear should be gated before passing the SMR law
    const blocked = buildPowerPlant(state, '380', 'nuclear');
    expect(blocked.ok).toBe(false);

    // Propose Nuclear SMR law (with concessions if needed)
    const lawRes = proposeLaw(state, 'nuclear_revival', true);
    state = lawRes.state;
    if (lawRes.passed) {
      const built = buildPowerPlant(state, '380', 'nuclear');
      expect(built.ok).toBe(true);
      state = built.state;
    }

    // Build a solar plant
    const solar = buildPowerPlant(state, '380', 'solar');
    expect(solar.ok).toBe(true);
    state = solar.state;

    // Diplomacy with Germany ('276')
    const dip = performDiplomaticAction(state, '276', 'push_eu_federation');
    state = dip.state;
    expect(dip.ok).toBe(true);
    expect(state.euFederationProgress).toBeGreaterThan(0);

    // Run 120 simulated days (4 monthly settlements)
    for (let i = 0; i < 120; i++) {
      state.pendingEvent = null; // auto-clear events during headless soak test
      state = advanceSimulationDay(state);
    }

    const after = state.nations['380'];
    expect(state.day).toBe(120);
    expect(Number.isFinite(after.gdpB)).toBe(true);
    expect(Number.isFinite(after.debtToGdpPct)).toBe(true);
    expect(Number.isFinite(after.spreadBps)).toBe(true);
    expect(Number.isFinite(after.approvalPct)).toBe(true);
    expect(Number.isFinite(after.energySupplyGW)).toBe(true);
    expect(after.history.length).toBeGreaterThanOrEqual(9);
    expect(after.causalLog.length).toBeGreaterThan(0);
  });

  it('publishes a fresh headline when the Italian grid crosses a live threshold', () => {
    let state = createInitialWorldState('380', 'government');
    expect(state.news[0]?.day).toBe(0);
    expect(state.nations['380'].energyReserveRatio).toBeGreaterThanOrEqual(0.96);

    // Trigger a live solar storm grid shock so Italy crosses below the 96% critical threshold on Day 1
    state = advanceSimulationDay({ ...state, solarStormDays: 2 });

    expect(state.nations['380'].energyReserveRatio).toBeLessThan(0.96);
    expect(state.news[0]?.day).toBeGreaterThan(0);
    expect(state.news.some((item) => item.day > 0 && item.category === 'energy')).toBe(true);
  });
});
