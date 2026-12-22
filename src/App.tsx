import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  BarChart3,
  Briefcase,
  Globe2,
  Landmark,
  Map as MapIcon,
  Newspaper,
  Pause,
  Play,
  Save,
  Scale,
  Swords,
  X,
  Zap,
} from 'lucide-react';
import {
  BudgetPolicy,
  CabinetDirectiveId,
  MapMode,
  MinistryId,
  PlantType,
  PlayerRole,
  SaveMeta,
  TaxPolicy,
  CampaignDirective,
  ReinforcementPriority,
  TreatyTerm,
  WorldState,
} from './engine/types';
import {
  formatBillions,
  formatSimDate,
} from './engine/constants';
import { createInitialWorldState, FEATURED_NATIONS } from './data/world2026';
import {
  advanceSimulationDay,
  buildPowerPlant,
  decommissionPowerPlant,
  resolveCrisisChoice,
  updateBudget,
  updateTaxes,
} from './engine/simulation';
import {
  forecastLawVote,
  performOppositionAction,
  proposeLaw,
} from './engine/politics';
import { DiplomaticActionId, performDiplomaticAction } from './engine/diplomacy';
import { setWarDirective, setWarPriority, settleWarTreaty } from './engine/war';
import { SanctionInstrument } from './engine/types';
import {
  appointMinister,
  computeCabinetModifiers,
  dismissMinister,
  executeCabinetDirective,
  recruitTechnocrat,
  resolveMinisterScandal,
  sendMinisterialMission,
} from './engine/cabinet';
import { ensureNationPoliticians } from './data/politicians';
import {
  deleteSaveSlot,
  listSaveSlots,
  loadGameSlot,
  saveGameSlot,
} from './engine/storage';
import { Globe3D } from './components/Globe3D';
import { WorldMapHOI4 } from './components/WorldMapHOI4';
import { StartScreen } from './components/StartScreen';
import { OverviewPanel } from './components/OverviewPanel';
import { GovernmentPanel } from './components/GovernmentPanel';
import { EconomyPanel } from './components/EconomyPanel';
import { EnergyPanel } from './components/EnergyPanel';
import { PoliticsPanel } from './components/PoliticsPanel';
import { DiplomacyPanel } from './components/DiplomacyPanel';
import { WarPanel } from './components/WarPanel';
import { NewsPanel } from './components/NewsPanel';
import { ForeignNationCard } from './components/ForeignNationCard';
import { CrisisModal } from './components/CrisisModal';
import { SaveLoadModal } from './components/SaveLoadModal';
import { FlagBadge } from './components/FlagBadge';

type DrawerTab = 'overview' | 'government' | 'economy' | 'energy' | 'politics' | 'diplomacy' | 'war' | 'news';
type MapViewMode = 'hoi4' | 'globe3d';

const MAP_MODES: Array<{ id: MapMode; label: string; legend: string }> = [
  { id: 'political', label: 'Politica', legend: 'Confini, rilievi e stati sovrani' },
  { id: 'gdp', label: 'PIL/cap', legend: 'Ardesia (<$5k) → Salvia → Ottone (>$50k)' },
  { id: 'energy', label: 'Energia', legend: 'Cremisi (Deficit) → Ocra → Oliva (Surplus)' },
  { id: 'stability', label: 'Stabilità', legend: 'Cremisi (Tensione) → Ocra → Oliva (Stabile)' },
  { id: 'diplomacy', label: 'Diplomazia', legend: 'Verde (Tu) · Blu (Alleati) · Grigio (Neutrali) · Rosso (Guerra)' },
  { id: 'inflation', label: 'Inflazione', legend: 'Oliva (<2.5%) → Ocra (5%) → Cremisi (>8%)' },
];

const SPEED_INTERVALS: Record<1 | 2 | 4 | 8, number> = {
  1: 850,
  2: 420,
  4: 185,
  8: 75,
};

interface ToastMessage {
  id: number;
  text: string;
  tone: 'info' | 'success' | 'warning' | 'danger';
}

export default function App() {
  // Start screen vs active simulation
  const [inMenu, setInMenu] = useState(true);
  const [menuNationIso, setMenuNationIso] = useState('380'); // Italia default!
  const [menuRole, setMenuRole] = useState<PlayerRole>('government');

  // Preview world for start screen background globe & live world once playing
  const [world, setWorld] = useState<WorldState>(() =>
    createInitialWorldState('380', 'government')
  );

  // UI state
  const [activeTab, setActiveTab] = useState<DrawerTab | null>(null);
  const [mapMode, setMapMode] = useState<MapMode>('political');
  const [mapView, setMapView] = useState<MapViewMode>('hoi4');
  const [selectedForeignIso, setSelectedForeignIso] = useState<string | null>(null);
  const [focusTarget, setFocusTarget] = useState<{ lat: number; lon: number; nonce: number } | null>(
    { lat: 41.9, lon: 12.5, nonce: 1 }
  );
  const [hoverInfo, setHoverInfo] = useState<{
    isoNum: string;
    x: number;
    y: number;
    province?: string;
  } | null>(null);
  const [showSaveModal, setShowSaveModal] = useState(false);
  const [saves, setSaves] = useState<SaveMeta[]>([]);
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const showToast = useCallback(
    (text: string, tone: ToastMessage['tone'] = 'info') => {
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
      setToast({ id: Date.now(), text, tone });
      toastTimerRef.current = window.setTimeout(() => {
        setToast(null);
      }, 4200);
    },
    []
  );

  const refreshSaves = useCallback(async () => {
    const list = await listSaveSlots();
    setSaves(list);
  }, []);

  useEffect(() => {
    refreshSaves();
  }, [refreshSaves]);

  const playerNation =
    world.nations[world.playerNationIso] ?? Object.values(world.nations)[0];

  const focusOnNation = useCallback(
    (isoNum: string, nationsMap?: Record<string, WorldState['nations'][string]>) => {
      const map = nationsMap ?? world.nations;
      const target = map[isoNum];
      if (!target) return;
      setFocusTarget((prev) => ({
        lat: target.lat,
        lon: target.lon,
        nonce: (prev?.nonce ?? 0) + 1,
      }));
    },
    [world.nations]
  );

  // Simulation heartbeat
  useEffect(() => {
    if (inMenu || world.paused || world.pendingEvent || showSaveModal) {
      return;
    }
    const ms = SPEED_INTERVALS[world.speed];
    const timer = window.setInterval(() => {
      setWorld((prev) => {
        if (prev.paused || prev.pendingEvent) return prev;
        return advanceSimulationDay(prev);
      });
    }, ms);
    return () => window.clearInterval(timer);
  }, [inMenu, world.paused, world.speed, world.pendingEvent, showSaveModal]);

  // Keyboard shortcuts (Space pause, 1-4 speed, Esc close overlays)
  useEffect(() => {
    if (inMenu) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (e.code === 'Space') {
        e.preventDefault();
        setWorld((prev) => ({ ...prev, paused: !prev.paused }));
      } else if (e.key === '1') {
        setWorld((prev) => ({ ...prev, speed: 1, paused: false }));
      } else if (e.key === '2') {
        setWorld((prev) => ({ ...prev, speed: 2, paused: false }));
      } else if (e.key === '3') {
        setWorld((prev) => ({ ...prev, speed: 4, paused: false }));
      } else if (e.key === '4') {
        setWorld((prev) => ({ ...prev, speed: 8, paused: false }));
      } else if (e.key === 'Escape') {
        if (showSaveModal) setShowSaveModal(false);
        else if (selectedForeignIso) setSelectedForeignIso(null);
        else if (activeTab) setActiveTab(null);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [inMenu, showSaveModal, selectedForeignIso, activeTab]);

  // Start Screen handlers
  const handleMenuSelectNation = useCallback(
    (isoNum: string) => {
      setMenuNationIso(isoNum);
      focusOnNation(isoNum);
    },
    [focusOnNation]
  );

  const handleStartGame = useCallback(() => {
    const fresh = createInitialWorldState(menuNationIso, menuRole);
    fresh.paused = false;
    setWorld(fresh);
    setSelectedForeignIso(null);
    setActiveTab(null);
    setMapMode('political');
    setInMenu(false);
    focusOnNation(menuNationIso, fresh.nations);
    const n = fresh.nations[menuNationIso];
    showToast(
      `Simulazione avviata: ${n?.flag ?? ''} ${n?.name ?? ''} (${menuRole === 'government' ? 'Governo' : 'Opposizione'})`,
      'success'
    );
  }, [menuNationIso, menuRole, focusOnNation, showToast]);

  // Globe interaction handlers
  const handleGlobeSelectNation = useCallback(
    (isoNum: string) => {
      if (!world.nations[isoNum]) return;
      if (inMenu) {
        setMenuNationIso(isoNum);
        focusOnNation(isoNum);
        return;
      }
      if (isoNum === world.playerNationIso) {
        setSelectedForeignIso(null);
        setActiveTab((prev) => prev ?? 'overview');
        focusOnNation(isoNum);
      } else {
        setActiveTab(null);
        setSelectedForeignIso(isoNum);
        focusOnNation(isoNum);
      }
    },
    [inMenu, world.nations, world.playerNationIso, focusOnNation]
  );

  const handleGlobeHover = useCallback(
    (isoNum: string | null, pos?: { x: number; y: number }, provinceName?: string | null) => {
      if (!isoNum || !pos) {
        setHoverInfo(null);
      } else {
        setHoverInfo({ isoNum, x: pos.x, y: pos.y, province: provinceName ?? undefined });
      }
    },
    []
  );

  // Action handlers
  const handleUpdateTaxes = useCallback((patch: Partial<TaxPolicy>) => {
    setWorld((prev) => updateTaxes(prev, prev.playerNationIso, patch));
  }, []);

  const handleUpdateBudget = useCallback((patch: Partial<BudgetPolicy>) => {
    setWorld((prev) => updateBudget(prev, prev.playerNationIso, patch));
  }, []);

  const handleBuildPlant = useCallback(
    (type: PlantType) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = buildPowerPlant(prev, prev.playerNationIso, type);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleDecommissionPlant = useCallback(
    (plantId: string) => {
      setWorld((prev) => decommissionPowerPlant(prev, prev.playerNationIso, plantId));
      showToast('Impianto elettrico dismesso dalla rete.', 'info');
    },
    [showToast]
  );

  const handleProposeLaw = useCallback(
    (lawId: string, useConcessions: boolean) => {
      let msg = '';
      let passed = false;
      setWorld((prev) => {
        const res = proposeLaw(prev, lawId, useConcessions);
        msg = res.message;
        passed = res.passed;
        return res.state;
      });
      setTimeout(() => showToast(msg, passed ? 'success' : 'danger'), 0);
    },
    [showToast]
  );

  const handleOppositionAction = useCallback(
    (action: 'rally' | 'no_confidence' | 'media_campaign' | 'shadow_budget') => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = performOppositionAction(prev, action);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleDiplomaticAction = useCallback(
    (targetIso: string, action: DiplomaticActionId, instruments?: SanctionInstrument[]) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = performDiplomaticAction(prev, targetIso, action, instruments ? { instruments } : undefined);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => {
        showToast(msg, ok ? 'success' : 'warning');
        if (ok && action === 'declare_war') {
          setSelectedForeignIso(null);
          setActiveTab('war');
        }
      }, 0);
    },
    [showToast]
  );

  const handleWarDirective = useCallback(
    (warId: string, directive: CampaignDirective) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = setWarDirective(prev, warId, directive);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleWarPriority = useCallback(
    (warId: string, priority: ReinforcementPriority) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = setWarPriority(prev, warId, priority);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleWarTreaty = useCallback(
    (warId: string, term: TreatyTerm) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = settleWarTreaty(prev, warId, term);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  // Government & Cabinet handlers
  const handleAppointMinister = useCallback(
    (ministryId: MinistryId, politicianId: string) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = appointMinister(prev, ministryId, politicianId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleDismissMinister = useCallback(
    (ministryId: MinistryId) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = dismissMinister(prev, ministryId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'info' : 'warning'), 0);
    },
    [showToast]
  );

  const handleRecruitTechnocrat = useCallback(
    (preferredMinistry?: MinistryId) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = recruitTechnocrat(prev, preferredMinistry);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleExecuteDirective = useCallback(
    (directiveId: CabinetDirectiveId) => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = executeCabinetDirective(prev, directiveId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleResolveScandal = useCallback(
    (politicianId: string, choice: 'dismiss' | 'defend' | 'inquiry') => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = resolveMinisterScandal(prev, politicianId, choice);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'info' : 'warning'), 0);
    },
    [showToast]
  );

  const handleMinisterialMission = useCallback(
    (targetIso: string, ministryId: 'foreign' | 'economy' | 'energy' | 'defense') => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = sendMinisterialMission(prev, targetIso, ministryId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleResolveCrisis = useCallback(
    (choiceId: string) => {
      setWorld((prev) => resolveCrisisChoice(prev, choiceId));
      showToast('Decisione di crisi applicata.', 'info');
    },
    [showToast]
  );

  // Save / Load handlers
  const handleSaveSlot = useCallback(
    async (slot: string) => {
      const res = await saveGameSlot(slot, world);
      if (res.ok) {
        await refreshSaves();
        showToast(`Partita salvata nello slot "${slot}" su disco D:!`, 'success');
      } else {
        showToast(`Errore salvataggio: ${res.error ?? 'sconosciuto'}`, 'danger');
      }
    },
    [world, refreshSaves, showToast]
  );

  const handleLoadSlot = useCallback(
    async (slot: string) => {
      const res = await loadGameSlot(slot);
      if (res.ok && res.state) {
        // Hydrate legacy saves without politicians cleanly
        const hydratedNations = Object.fromEntries(
          Object.entries(res.state.nations).map(([iso, n]) => [
            iso,
            n.politicians && n.politicians.length > 0
              ? n
              : { ...n, politicians: ensureNationPoliticians(n) },
          ])
        );
        const loaded = { ...res.state, nations: hydratedNations, paused: true };
        setWorld(loaded);
        setSelectedForeignIso(null);
        setInMenu(false);
        setActiveTab(null);
        focusOnNation(loaded.playerNationIso, loaded.nations);
        showToast(`Partita "${slot}" caricata (in pausa).`, 'success');
      } else {
        showToast(`Impossibile caricare "${slot}": ${res.error ?? ''}`, 'danger');
      }
    },
    [focusOnNation, showToast]
  );

  const handleDeleteSlot = useCallback(
    async (slot: string) => {
      await deleteSaveSlot(slot);
      await refreshSaves();
      showToast(`Salvataggio "${slot}" eliminato.`, 'info');
    },
    [refreshSaves, showToast]
  );

  const hoveredNation = hoverInfo ? world.nations[hoverInfo.isoNum] : null;
  const inspectedNation = selectedForeignIso ? world.nations[selectedForeignIso] : null;
  const currentMapMeta = MAP_MODES.find((m) => m.id === mapMode) ?? MAP_MODES[0];

  const drawerTitle = useMemo(() => {
    switch (activeTab) {
      case 'overview':
        return 'Stato';
      case 'government':
        return 'Governo';
      case 'economy':
        return 'Economia';
      case 'energy':
        return 'Energia';
      case 'politics':
        return 'Politica';
      case 'diplomacy':
        return 'Mondo';
      case 'war':
        return 'Guerra';
      case 'news':
        return 'Notizie';
      default:
        return '';
    }
  }, [activeTab]);

  const energyWarning = playerNation && playerNation.energyReserveRatio < 0.96;
  const politicsWarning =
    playerNation && (playerNation.activeStrikes.length > 0 || playerNation.unrestPct > 50);
  const cabinetMods = useMemo(
    () => (playerNation ? computeCabinetModifiers(playerNation) : null),
    [playerNation]
  );
  const governmentWarning = Boolean(
    cabinetMods &&
      (cabinetMods.activeScandals > 0 || cabinetMods.filledMinistries < cabinetMods.totalMinistries)
  );

  return (
    <div style={{ width: '100vw', height: '100vh', overflow: 'hidden', position: 'relative' }}>
      {/* Full-bleed Strategic World Map (HOI4 Default + Optional 3D Globe) */}
      <div className="globe-canvas-layer">
        {mapView === 'hoi4' ? (
          <WorldMapHOI4
            nations={world.nations}
            playerNationIso={inMenu ? menuNationIso : world.playerNationIso}
            selectedNationIso={inMenu ? menuNationIso : selectedForeignIso}
            mapMode={inMenu ? 'political' : mapMode}
            activeWars={world.activeWars}
            focusTarget={focusTarget}
            inMenu={inMenu}
            onSelectNation={handleGlobeSelectNation}
            onHoverNation={handleGlobeHover}
          />
        ) : (
          <Globe3D
            nations={world.nations}
            playerNationIso={inMenu ? menuNationIso : world.playerNationIso}
            selectedNationIso={inMenu ? menuNationIso : selectedForeignIso}
            mapMode={inMenu ? 'political' : mapMode}
            activeWars={world.activeWars}
            focusTarget={focusTarget}
            autoRotate={inMenu}
            onSelectNation={handleGlobeSelectNation}
            onHoverNation={handleGlobeHover}
          />
        )}
      </div>

      {/* Globe Hover Tooltip */}
      {hoveredNation && hoverInfo && (
        <div
          className="globe-tooltip"
          style={{
            left: Math.min(window.innerWidth - 240, hoverInfo.x + 16),
            top: Math.max(66, Math.min(window.innerHeight - 130, hoverInfo.y + 14)),
          }}
        >
          <div className="tooltip-header">
            <FlagBadge iso2={hoveredNation.iso2} size={18} />
            <div>
              <div style={{ fontWeight: 700, fontSize: 13, color: '#ece7da' }}>{hoveredNation.name}</div>
              {hoverInfo.province && (
                <div style={{ fontSize: 11, color: '#e0dcd0' }}>{hoverInfo.province}</div>
              )}
              <div style={{ fontSize: 10.5, color: '#9aa4ae' }}>
                {hoveredNation.alliances.join(' · ') || hoveredNation.continent}
              </div>
            </div>
          </div>
          <div className="tooltip-metrics num">
            <div className="tooltip-row">
              <span>PIL</span>
              <strong>{formatBillions(hoveredNation.gdpB)}</strong>
            </div>
            <div className="tooltip-row">
              <span>Energia</span>
              <strong style={{ color: hoveredNation.energyReserveRatio < 0.95 ? '#c76868' : '#74a882' }}>
                {Math.round(hoveredNation.energyReserveRatio * 100)}%
              </strong>
            </div>
            <div className="tooltip-row">
              <span>Stabilità</span>
              <strong>{Math.round(hoveredNation.stabilityPct)}%</strong>
            </div>
            {!inMenu && hoveredNation.isoNum !== playerNation.isoNum && (
              <div className="tooltip-row">
                <span>Relazioni</span>
                <strong
                  style={{
                    color:
                      (playerNation.relations[hoveredNation.isoNum] ?? 0) >= 25
                        ? '#74a882'
                        : (playerNation.relations[hoveredNation.isoNum] ?? 0) < -15
                          ? '#c76868'
                          : '#c2c8ce',
                  }}
                >
                  {(playerNation.relations[hoveredNation.isoNum] ?? 0) >= 0 ? '+' : ''}
                  {Math.round(playerNation.relations[hoveredNation.isoNum] ?? 0)}
                </strong>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Start Screen vs In-Game HUD */}
      {inMenu ? (
        <StartScreen
          nations={world.nations}
          featuredIsos={FEATURED_NATIONS}
          selectedIso={menuNationIso}
          selectedRole={menuRole}
          saves={saves}
          onSelectNation={handleMenuSelectNation}
          onSelectRole={setMenuRole}
          onStartGame={handleStartGame}
          onOpenLoadModal={() => setShowSaveModal(true)}
        />
      ) : (
        <div className="app-shell">
          {/* Top Telemetry HUD */}
          <header className="top-hud">
            <div className="hud-left">
              <button
                className="hud-nation-btn"
                onClick={() => {
                  setSelectedForeignIso(null);
                  focusOnNation(playerNation.isoNum);
                }}
                title="Centra il globo sulla tua nazione"
              >
                <FlagBadge iso2={playerNation.iso2} size={20} />
                <div style={{ textAlign: 'left' }}>
                  <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da', lineHeight: 1.1 }}>
                    {playerNation.name}
                  </div>
                  <div
                    style={{
                      fontSize: 10,
                      fontWeight: 700,
                      textTransform: 'uppercase',
                      color: world.playerRole === 'government' ? '#74a882' : '#c9a359',
                    }}
                  >
                    {world.playerRole === 'government' ? 'Governo' : 'Opposizione'}
                  </div>
                </div>
              </button>
            </div>

            <div className="hud-kpis">
              <div
                className="hud-kpi-chip"
                onClick={() => {
                  setSelectedForeignIso(null);
                  setActiveTab('economy');
                }}
                style={{ cursor: 'pointer' }}
              >
                <span className="kpi-label">PIL</span>
                <span className="kpi-value num">
                  {formatBillions(playerNation.gdpB)}{' '}
                  <small style={{ color: playerNation.gdpGrowthPct >= 0 ? '#74a882' : '#c76868' }}>
                    {playerNation.gdpGrowthPct >= 0 ? '+' : ''}
                    {playerNation.gdpGrowthPct.toFixed(1)}%
                  </small>
                </span>
              </div>

              <div
                className={`hud-kpi-chip ${playerNation.monthlyBalanceB < -4 ? 'state-warn' : ''}`}
                onClick={() => {
                  setSelectedForeignIso(null);
                  setActiveTab('economy');
                }}
                style={{ cursor: 'pointer' }}
              >
                <span className="kpi-label">Cassa</span>
                <span className="kpi-value num">
                  {formatBillions(playerNation.treasuryB)}
                </span>
              </div>

              <div
                className={`hud-kpi-chip ${playerNation.spreadBps > 220 ? 'state-danger' : ''}`}
                onClick={() => {
                  setSelectedForeignIso(null);
                  setActiveTab('economy');
                }}
                style={{ cursor: 'pointer' }}
              >
                <span className="kpi-label">Debito</span>
                <span className="kpi-value num">
                  {playerNation.debtToGdpPct.toFixed(0)}%
                </span>
              </div>

              <div
                className={`hud-kpi-chip ${energyWarning ? 'state-danger' : 'state-ok'}`}
                onClick={() => {
                  setSelectedForeignIso(null);
                  setActiveTab('energy');
                }}
                style={{ cursor: 'pointer' }}
              >
                <span className="kpi-label">Energia</span>
                <span className="kpi-value num">
                  {Math.round(playerNation.energyReserveRatio * 100)}%
                </span>
              </div>

              <div
                className={`hud-kpi-chip ${playerNation.approvalPct < 38 ? 'state-danger' : playerNation.approvalPct < 48 ? 'state-warn' : 'state-ok'}`}
                onClick={() => {
                  setSelectedForeignIso(null);
                  setActiveTab('politics');
                }}
                style={{ cursor: 'pointer' }}
              >
                <span className="kpi-label">Consenso</span>
                <span className="kpi-value num">
                  {Math.round(playerNation.approvalPct)}%
                </span>
              </div>
            </div>

            <div className="hud-right">
              <div className="hud-date-box num">{formatSimDate(world.day)}</div>
              <div className="speed-controls">
                <button
                  className={`speed-btn ${world.paused ? 'paused' : ''}`}
                  title="Pausa / Riprendi (Spazio)"
                  onClick={() => setWorld((prev) => ({ ...prev, paused: !prev.paused }))}
                >
                  {world.paused ? <Play size={13} /> : <Pause size={13} />}
                </button>
                {([1, 2, 4, 8] as const).map((spd) => (
                  <button
                    key={spd}
                    className={`speed-btn num ${!world.paused && world.speed === spd ? 'active' : ''}`}
                    onClick={() => setWorld((prev) => ({ ...prev, speed: spd, paused: false }))}
                  >
                    {spd}x
                  </button>
                ))}
              </div>
              <button
                className="btn btn-ghost"
                style={{ padding: '6px 10px' }}
                onClick={() => setShowSaveModal(true)}
                title="Salva / Carica / Menu"
              >
                <Save size={14} />
                Salva
              </button>
            </div>
          </header>

          {/* Left Navigation Rail */}
          <nav className="nav-rail">
            {[
              { id: 'overview' as const, label: 'Stato', icon: <Activity size={18} />, alert: false },
              { id: 'government' as const, label: 'Governo', icon: <Briefcase size={18} />, alert: governmentWarning },
              { id: 'economy' as const, label: 'Economia', icon: <BarChart3 size={18} />, alert: false },
              { id: 'energy' as const, label: 'Energia', icon: <Zap size={18} />, alert: energyWarning },
              { id: 'politics' as const, label: 'Politica', icon: <Scale size={18} />, alert: politicsWarning },
              { id: 'diplomacy' as const, label: 'Mondo', icon: <Globe2 size={18} />, alert: false },
              { id: 'war' as const, label: 'Guerra', icon: <Swords size={18} />, alert: playerNation.atWarWith.length > 0 },
              { id: 'news' as const, label: 'Notizie', icon: <Newspaper size={18} />, alert: false },
            ].map((item) => {
              const isActive = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  className={`nav-rail-btn ${isActive ? 'active' : ''}`}
                  onClick={() => {
                    setSelectedForeignIso(null);
                    setActiveTab((prev) => (prev === item.id ? null : item.id));
                  }}
                >
                  {item.icon}
                  <span className="nav-rail-label">{item.label}</span>
                  {item.alert && <span className="nav-rail-badge" />}
                </button>
              );
            })}
          </nav>

          {/* Docked Command Drawer */}
          {activeTab && (
            <aside className="command-drawer">
              <div className="drawer-header">
                <div className="drawer-title-group">
                  <Landmark size={16} color="#c8ae74" />
                  <h2 style={{ margin: 0, fontSize: 15, fontWeight: 700, color: '#ece7da' }}>
                    {drawerTitle}
                  </h2>
                </div>
                <button
                  className="btn btn-ghost"
                  style={{ padding: 5 }}
                  onClick={() => setActiveTab(null)}
                  title="Nascondi pannello per esplorare il globo"
                >
                  <X size={15} />
                </button>
              </div>
              <div className="drawer-body">
                {activeTab === 'overview' && (
                  <OverviewPanel
                    world={world}
                    nation={playerNation}
                    onNavigateTab={(t) => setActiveTab(t)}
                  />
                )}
                {activeTab === 'government' && (
                  <GovernmentPanel
                    world={world}
                    nation={playerNation}
                    onAppointMinister={handleAppointMinister}
                    onDismissMinister={handleDismissMinister}
                    onRecruitTechnocrat={handleRecruitTechnocrat}
                    onExecuteDirective={handleExecuteDirective}
                    onResolveScandal={handleResolveScandal}
                  />
                )}
                {activeTab === 'economy' && (
                  <EconomyPanel
                    nation={playerNation}
                    market={world.market}
                    playerRole={world.playerRole}
                    onUpdateTaxes={handleUpdateTaxes}
                    onUpdateBudget={handleUpdateBudget}
                  />
                )}
                {activeTab === 'energy' && (
                  <EnergyPanel
                    nation={playerNation}
                    playerRole={world.playerRole}
                    onBuildPlant={handleBuildPlant}
                    onDecommissionPlant={handleDecommissionPlant}
                  />
                )}
                {activeTab === 'politics' && (
                  <PoliticsPanel
                    world={world}
                    nation={playerNation}
                    getVoteForecast={forecastLawVote}
                    onProposeLaw={handleProposeLaw}
                    onOppositionAction={handleOppositionAction}
                  />
                )}
                {activeTab === 'war' && (
                  <WarPanel
                    world={world}
                    player={playerNation}
                    onDirective={handleWarDirective}
                    onPriority={handleWarPriority}
                    onTreaty={handleWarTreaty}
                    onInspectNation={(iso) => {
                      setActiveTab(null);
                      setSelectedForeignIso(iso);
                      focusOnNation(iso);
                    }}
                  />
                )}
                {activeTab === 'diplomacy' && (
                  <DiplomacyPanel
                    world={world}
                    player={playerNation}
                    onInspectNation={(iso) => {
                      setActiveTab(null);
                      setSelectedForeignIso(iso);
                      focusOnNation(iso);
                    }}
                    onDiplomaticAction={handleDiplomaticAction}
                  />
                )}
                {activeTab === 'news' && (
                  <NewsPanel
                    news={world.news}
                    onFocusNation={(iso) => {
                      if (iso !== playerNation.isoNum) {
                        setActiveTab(null);
                        setSelectedForeignIso(iso);
                      }
                      focusOnNation(iso);
                    }}
                  />
                )}
              </div>
            </aside>
          )}

          {/* Selected Foreign Nation Inspector Card */}
          {inspectedNation && inspectedNation.isoNum !== playerNation.isoNum && (
            <ForeignNationCard
              world={world}
              player={playerNation}
              target={inspectedNation}
              onClose={() => setSelectedForeignIso(null)}
              onDiplomaticAction={handleDiplomaticAction}
              onMinisterialMission={handleMinisterialMission}
            />
          )}

          {/* Bottom-Right Map Mode & Projection Switcher */}
          <div className="map-mode-dock">
            <div className="map-legend">
              <span style={{ fontSize: 10.5, color: '#d8d2c3', fontWeight: 600 }}>
                {currentMapMeta.label}:
              </span>{' '}
              <span style={{ fontSize: 10.5, color: '#9aa4ae' }}>{currentMapMeta.legend}</span>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <div className="map-mode-pill">
                <button
                  className={`map-mode-btn ${mapView === 'hoi4' ? 'active' : ''}`}
                  onClick={() => setMapView('hoi4')}
                  title="Mappa tattica piana stile Hearts of Iron IV"
                >
                  <MapIcon size={13} />
                  <span>Mappa</span>
                </button>
                <button
                  className={`map-mode-btn ${mapView === 'globe3d' ? 'active' : ''}`}
                  onClick={() => setMapView('globe3d')}
                  title="Globo 3D cartografico"
                >
                  <Globe2 size={13} />
                  <span>Globo 3D</span>
                </button>
              </div>
              <label className="map-mode-pill map-mode-select-wrap">
                <span className="map-mode-select-label">Colori</span>
                <select
                  className="map-mode-select"
                  value={mapMode}
                  onChange={(e) => setMapMode(e.target.value as MapMode)}
                  aria-label="Colorazione della mappa"
                >
                  {MAP_MODES.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.label}
                    </option>
                  ))}
                </select>
              </label>
            </div>
          </div>

          {/* Bottom Breaking News Ticker */}
          <footer className="news-ticker">
            <div className="ticker-label">LIVE</div>
            <div className="ticker-viewport">
              {world.news[0] && (
                <button
                  className={`ticker-item severity-${world.news[0].severity}`}
                  onClick={() => {
                    setSelectedForeignIso(null);
                    setActiveTab('news');
                  }}
                >
                  <span className="num" style={{ opacity: 0.7, marginRight: 5 }}>
                    [{world.news[0].dateStr}]
                  </span>
                  {world.news[0].title}
                </button>
              )}
            </div>
          </footer>
        </div>
      )}

      {/* Toast Feedback */}
      {toast && (
        <div
          style={{
            position: 'fixed',
            top: 70,
            left: '50%',
            transform: 'translateX(-50%)',
            zIndex: 60,
            padding: '9px 16px',
            borderRadius: 10,
            background:
              toast.tone === 'success'
                ? 'rgba(34, 52, 40, 0.95)'
                : toast.tone === 'danger'
                  ? 'rgba(66, 30, 32, 0.95)'
                  : toast.tone === 'warning'
                    ? 'rgba(64, 50, 28, 0.95)'
                    : 'rgba(22, 26, 32, 0.95)',
            border:
              toast.tone === 'success'
                ? '1px solid rgba(110, 168, 125, 0.5)'
                : toast.tone === 'danger'
                  ? '1px solid rgba(194, 93, 93, 0.55)'
                  : toast.tone === 'warning'
                    ? '1px solid rgba(201, 163, 89, 0.5)'
                    : '1px solid rgba(196, 172, 118, 0.42)',
            color: '#ece7da',
            fontSize: 13,
            fontWeight: 600,
            boxShadow: '0 12px 32px rgba(0, 0, 0, 0.5)',
            pointerEvents: 'none',
          }}
        >
          {toast.text}
        </div>
      )}

      {/* Crisis Event Modal */}
      {!inMenu && world.pendingEvent && (
        <CrisisModal event={world.pendingEvent} onChoose={handleResolveCrisis} />
      )}

      {/* Save / Load Modal */}
      {showSaveModal && (
        <SaveLoadModal
          world={inMenu ? null : world}
          saves={saves}
          onRefreshSaves={refreshSaves}
          onSave={handleSaveSlot}
          onLoad={handleLoadSlot}
          onDelete={handleDeleteSlot}
          onReturnToMenu={
            inMenu
              ? undefined
              : () => {
                  setShowSaveModal(false);
                  setInMenu(true);
                  setSelectedForeignIso(null);
                }
          }
          onClose={() => setShowSaveModal(false)}
        />
      )}
    </div>
  );
}
