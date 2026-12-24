import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  BarChart3,
  Briefcase,
  Eye,
  Globe2,
  Map as MapIcon,
  Menu,
  Minus,
  Newspaper,
  Pause,
  Play,
  Save,
  Scale,
  Square,
  Swords,
  X,
  Zap,
} from 'lucide-react';
import {
  BudgetPolicy,
  CabinetDirectiveId,
  CampaignActionId,
  CampaignDirective,
  CampaignPlankId,
  CareerStartConfig,
  CounterIntelPosture,
  CovertOpType,
  IntelBudgetLevel,
  MapMode,
  MinistryId,
  NationKpiBreakdowns,
  PlantType,
  PlayerRole,
  ReinforcementPriority,
  SaveMeta,
  SummitTrack,
  TaxPolicy,
  TreatyTerm,
  TreatyType,
  WorldState,
} from './engine/types';
import {
  formatBillions,
  formatSimDate,
} from './engine/constants';
import {
  DEFAULT_SETTINGS,
  GameSettings,
  loadGameSettings,
  saveGameSettings,
} from './engine/settings';
import {
  applyAudioSettings,
  initAudioEngine,
  playAlert,
  playNationSelect,
  playPauseToggle,
  playUiClick,
} from './engine/audio';
import { createInitialWorldState, FEATURED_NATIONS } from './data/world2026';
import {
  advanceSimulationDay,
  buildPowerPlant,
  computeNationBreakdowns,
  decommissionPowerPlant,
  resolveCrisisChoice,
  updateBudget,
  updateTaxes,
} from './engine/simulation';
import {
  acknowledgeInstitutionalOutcome,
  evaluateMandateProgress,
  getInstitutionalRiskStatus,
} from './engine/mandate';
import {
  forecastLawVote,
  performOppositionAction,
  proposeLaw,
} from './engine/politics';
import {
  callSnapElection,
  executeCampaignAction,
  getCareerRankMeta,
  toggleCampaignPlank,
} from './engine/campaign';
import { DiplomaticActionId, performDiplomaticAction } from './engine/diplomacy';
import {
  ensureWorldDiplomacy,
  holdOfficialSummit,
  proposeDetailedTreaty,
  renewTreaty,
  respondToDiplomaticProposal,
  revokeTreaty,
} from './engine/diplomacyAdvanced';
import { setWarDirective, setWarPriority, settleWarTreaty } from './engine/war';
import { SanctionInstrument } from './engine/types';
import {
  appointMinister,
  computeCabinetModifiers,
  dismissMinister,
  executeCabinetDirective,
  recruitTechnocrat,
  resolveMinisterScandal,
} from './engine/cabinet';
import {
  assignAgentToNetwork,
  exfiltrateNetwork,
  exploitDossier,
  getIntelWarningStatus,
  launchCovertOperation,
  recruitAgent,
  runCounterIntelSweep,
  setBudgetLevel,
  setCounterIntelPosture,
} from './engine/intelligence';
import { ensureNationPoliticians } from './data/politicians';
import {
  applyDesktopDisplayMode,
  deleteSaveSlot,
  isDesktopEnv,
  listSaveSlots,
  loadGameSlot,
  quitDesktopApp,
  saveGameSlot,
  sendDesktopWindowControl,
} from './engine/storage';
import { Globe3D } from './components/Globe3D';
import { WorldMapHOI4 } from './components/WorldMapHOI4';
import { StartScreen } from './components/StartScreen';
import { OverviewPanel } from './components/OverviewPanel';
import { GovernmentPanel } from './components/GovernmentPanel';
import { EconomyPanel } from './components/EconomyPanel';
import { EnergyPanel } from './components/EnergyPanel';
import { PoliticsPanel } from './components/PoliticsPanel';
import { DiplomacyPanel, DiplomacySubTab } from './components/DiplomacyPanel';
import { WarPanel } from './components/WarPanel';
import { IntelligencePanel } from './components/IntelligencePanel';
import { NewsPanel } from './components/NewsPanel';
import { ForeignNationCard } from './components/ForeignNationCard';
import { CrisisModal } from './components/CrisisModal';
import { ElectionResultModal } from './components/ElectionResultModal';
import { OutcomeModal } from './components/OutcomeModal';
import { SaveLoadModal } from './components/SaveLoadModal';
import { PauseMenuModal } from './components/PauseMenuModal';
import { SettingsModal, SettingsTab } from './components/SettingsModal';
import { FlagBadge } from './components/FlagBadge';

type DrawerTab = 'overview' | 'government' | 'economy' | 'energy' | 'politics' | 'diplomacy' | 'war' | 'intelligence' | 'news';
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
  const [careerConfig, setCareerConfig] = useState<CareerStartConfig>({
    enabled: false,
    firstName: 'Lorenzo',
    lastName: 'Conti',
    gender: 'M',
    portraitKey: 'pool_m_1',
    partyId: 'it_pd',
    initialPlanks: ['salario_welfare', 'scudo_bollette', 'giovani_digitale'],
  });
  const [politicsSubTab, setPoliticsSubTab] = useState<
    'situation' | 'laws' | 'groups' | 'elections' | undefined
  >(undefined);

  // Preview world for start screen background map & live world once playing
  const [world, setWorld] = useState<WorldState>(() =>
    createInitialWorldState('380', 'government')
  );

  // Persistent audio & graphics settings
  const [settings, setSettings] = useState<GameSettings>(() => loadGameSettings());

  // UI state
  const [activeTab, setActiveTab] = useState<DrawerTab | null>(null);
  const [mapMode, setMapMode] = useState<MapMode>('political');
  const [mapView, setMapView] = useState<MapViewMode>('hoi4');
  const [selectedForeignIso, setSelectedForeignIso] = useState<string | null>(null);
  const [intelTargetIso, setIntelTargetIso] = useState<string | null>(null);
  const [diplomacySubTab, setDiplomacySubTab] = useState<DiplomacySubTab | undefined>(undefined);
  const [diplomacyTargetIso, setDiplomacyTargetIso] = useState<string | null>(null);
  const [diplomacyNavNonce, setDiplomacyNavNonce] = useState(0);
  const [hoveredHudKpi, setHoveredHudKpi] = useState<keyof NationKpiBreakdowns | null>(null);
  const [focusTarget, setFocusTarget] = useState<{ lat: number; lon: number; nonce: number } | null>(
    { lat: 41.9, lon: 12.5, nonce: 1 }
  );
  // Zero-stutter hover tooltip (DOM ref coordinates, React state ONLY when hovered country changes)
  const [hoveredIso, setHoveredIso] = useState<string | null>(null);
  const [hoveredProvince, setHoveredProvince] = useState<string | null>(null);
  const hoveredIsoRef = useRef<string | null>(null);
  const hoveredProvinceRef = useRef<string | null>(null);
  const hoverPosRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });
  const tooltipRef = useRef<HTMLDivElement | null>(null);

  // Zero-lag live FPS badge refs (throttled ~2x/sec)
  const fpsValueRef = useRef<HTMLSpanElement | null>(null);
  const fpsDotRef = useRef<HTMLSpanElement | null>(null);
  const lastFpsSampleRef = useRef<{ value: number | null; ts: number }>({ value: null, ts: 0 });

  // Overlays & modals
  const [showPauseMenu, setShowPauseMenu] = useState(false);
  const [showSettingsModal, setShowSettingsModal] = useState(false);
  const [settingsInitialTab, setSettingsInitialTab] = useState<SettingsTab>('audio');
  const [showSaveModal, setShowSaveModal] = useState(false);
  const [saves, setSaves] = useState<SaveMeta[]>([]);
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const wasPausedBeforePauseMenuRef = useRef<boolean>(false);
  const lastAlertEventIdRef = useRef<string | null>(null);

  // Live refs keep map & drawer callbacks referentially stable across 8x simulation ticks
  const worldRef = useRef<WorldState>(world);
  worldRef.current = world;
  const inMenuRef = useRef<boolean>(inMenu);
  inMenuRef.current = inMenu;
  const showPauseMenuRef = useRef<boolean>(showPauseMenu);
  showPauseMenuRef.current = showPauseMenu;

  // Initialize offline Web Audio engine once on mount
  useEffect(() => {
    initAudioEngine(settings.audio);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Sync audio settings smoothly in real time
  useEffect(() => {
    applyAudioSettings(settings.audio);
  }, [settings.audio]);

  const showDesktopTitlebar = isDesktopEnv() && settings.graphics.displayMode === 'windowed';

  // Sync desktop display mode and custom windowed titlebar offset
  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.style.setProperty(
        '--desktop-bar-h',
        showDesktopTitlebar ? '30px' : '0px'
      );
    }
    if (isDesktopEnv()) {
      void applyDesktopDisplayMode(settings.graphics.displayMode);
    }
  }, [settings.graphics.displayMode, showDesktopTitlebar]);

  // Play understated tactical alert when a new crisis event arrives
  useEffect(() => {
    const eventId = !inMenu && world.pendingEvent ? world.pendingEvent.id : null;
    if (eventId && eventId !== lastAlertEventIdRef.current) {
      lastAlertEventIdRef.current = eventId;
      playAlert();
    } else if (!eventId) {
      lastAlertEventIdRef.current = null;
    }
  }, [inMenu, world.pendingEvent]);

  const handleChangeSettings = useCallback((next: GameSettings) => {
    const modeChanged = next.graphics.displayMode !== settings.graphics.displayMode;
    setSettings(next);
    saveGameSettings(next);
    applyAudioSettings(next.audio);
    if (modeChanged && !isDesktopEnv()) {
      void applyDesktopDisplayMode(next.graphics.displayMode);
    }
  }, [settings.graphics.displayMode]);

  const handleResetSettings = useCallback(() => {
    const defaults: GameSettings = {
      audio: { ...DEFAULT_SETTINGS.audio },
      graphics: { ...DEFAULT_SETTINGS.graphics },
    };
    setSettings(defaults);
    saveGameSettings(defaults);
    applyAudioSettings(defaults.audio);
    if (!isDesktopEnv()) {
      void applyDesktopDisplayMode(defaults.graphics.displayMode);
    }
  }, []);

  const handleToggleMute = useCallback(() => {
    setSettings((prev) => {
      const next: GameSettings = {
        ...prev,
        audio: { ...prev.audio, muted: !prev.audio.muted },
      };
      saveGameSettings(next);
      applyAudioSettings(next.audio);
      if (!next.audio.muted) {
        window.setTimeout(() => playUiClick(), 20);
      }
      return next;
    });
  }, []);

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

  const clearHover = useCallback(() => {
    if (hoveredIsoRef.current !== null) {
      hoveredIsoRef.current = null;
      setHoveredIso(null);
    }
    if (hoveredProvinceRef.current !== null) {
      hoveredProvinceRef.current = null;
      setHoveredProvince(null);
    }
  }, []);

  const focusOnNation = useCallback(
    (isoNum: string, nationsMap?: Record<string, WorldState['nations'][string]>) => {
      clearHover();
      const map = nationsMap ?? worldRef.current.nations;
      const target = map[isoNum];
      if (!target) return;
      setFocusTarget((prev) => ({
        lat: target.lat,
        lon: target.lon,
        nonce: (prev?.nonce ?? 0) + 1,
      }));
    },
    [clearHover]
  );

  // Pause Menu open / close with clean automatic simulation pause & restore
  const handleOpenPauseMenu = useCallback(() => {
    if (showPauseMenuRef.current) return;
    clearHover();
    wasPausedBeforePauseMenuRef.current = worldRef.current.paused;
    setWorld((prev) => (prev.paused ? prev : { ...prev, paused: true }));
    setShowPauseMenu(true);
    playPauseToggle(true);
  }, [clearHover]);

  const handleClosePauseMenu = useCallback(() => {
    setShowPauseMenu(false);
    const shouldStayPaused = wasPausedBeforePauseMenuRef.current;
    setWorld((prev) => (prev.paused === shouldStayPaused ? prev : { ...prev, paused: shouldStayPaused }));
    playPauseToggle(shouldStayPaused);
  }, []);

  const handleOpenSettings = useCallback((tab: SettingsTab = 'audio') => {
    setSettingsInitialTab(tab);
    setShowSettingsModal(true);
  }, []);

  const handleOpenAudioSettings = useCallback(() => {
    handleOpenSettings('audio');
  }, [handleOpenSettings]);

  const handleOpenControlsSettings = useCallback(() => {
    handleOpenSettings('controls');
  }, [handleOpenSettings]);

  const handleCloseSettingsModal = useCallback(() => {
    setShowSettingsModal(false);
  }, []);

  const handleOpenSaveModal = useCallback(() => {
    setShowSaveModal(true);
  }, []);

  const handleCloseSaveModal = useCallback(() => {
    setShowSaveModal(false);
  }, []);

  const handleReturnToMainMenu = useCallback(() => {
    clearHover();
    setShowPauseMenu(false);
    setShowSaveModal(false);
    setShowSettingsModal(false);
    setSelectedForeignIso(null);
    setIntelTargetIso(null);
    setDiplomacySubTab(undefined);
    setDiplomacyTargetIso(null);
    setActiveTab(null);
    setWorld((prev) => ({ ...prev, paused: true }));
    setInMenu(true);
  }, [clearHover]);

  const handleQuitGame = useCallback(async () => {
    const exited = await quitDesktopApp();
    if (!exited) {
      showToast('In modalità browser, chiudi la scheda per uscire da GeoNexus 2026.', 'info');
    }
  }, [showToast]);

  // Live FPS receiver (throttled ~2x/sec directly via DOM refs so HUD causes zero React re-renders)
  const handleFpsUpdate = useCallback((fps: number) => {
    const now = performance.now();
    const prev = lastFpsSampleRef.current;
    if (prev.value !== null && now - prev.ts < 450) return;

    const rounded = Math.max(0, Math.round(fps));
    lastFpsSampleRef.current = { value: rounded, ts: now };

    if (fpsValueRef.current) {
      fpsValueRef.current.textContent = `${rounded} FPS`;
    }
    if (fpsDotRef.current) {
      fpsDotRef.current.style.background =
        rounded >= 50 ? '#6ea87d' : rounded >= 30 ? '#c99d50' : '#c25d5d';
    }
  }, []);

  // Reset FPS readout & clear any stale map tooltip when switching renderers (Issue #29)
  useEffect(() => {
    clearHover();
    lastFpsSampleRef.current = { value: null, ts: 0 };
    if (fpsValueRef.current) {
      fpsValueRef.current.textContent = '-- FPS';
    }
  }, [mapView, settings.graphics.showFps, clearHover]);

  const hasActiveOutcomeModal = Boolean(world.gameOutcome && !world.gameOutcome.acknowledged);

  // Simulation heartbeat
  useEffect(() => {
    if (
      inMenu ||
      world.paused ||
      world.pendingEvent ||
      world.pendingElectionResult ||
      hasActiveOutcomeModal ||
      showSaveModal ||
      showPauseMenu ||
      showSettingsModal
    ) {
      return;
    }
    const ms = SPEED_INTERVALS[world.speed];
    const timer = window.setInterval(() => {
      setWorld((prev) => {
        if (
          prev.paused ||
          prev.pendingEvent ||
          prev.pendingElectionResult ||
          (prev.gameOutcome && !prev.gameOutcome.acknowledged)
        ) {
          return prev;
        }
        return advanceSimulationDay(prev);
      });
    }, ms);
    return () => window.clearInterval(timer);
  }, [
    inMenu,
    world.paused,
    world.speed,
    world.pendingEvent,
    world.pendingElectionResult,
    hasActiveOutcomeModal,
    showSaveModal,
    showPauseMenu,
    showSettingsModal,
  ]);

  // Keyboard shortcuts (Space pause, 1-4 speed, Esc close overlays / toggle Pause Menu)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

      if (e.key === 'F11' || (e.altKey && e.key === 'Enter')) {
        e.preventDefault();
        playUiClick();
        setSettings((prev) => {
          const nextMode = prev.graphics.displayMode === 'fullscreen' ? 'windowed' : 'fullscreen';
          const next: GameSettings = {
            ...prev,
            graphics: { ...prev.graphics, displayMode: nextMode },
          };
          saveGameSettings(next);
          if (!isDesktopEnv()) {
            void applyDesktopDisplayMode(nextMode);
          }
          return next;
        });
        return;
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        if (showSettingsModal) {
          playUiClick();
          setShowSettingsModal(false);
        } else if (showSaveModal) {
          playUiClick();
          setShowSaveModal(false);
        } else if (!inMenu && showPauseMenu) {
          handleClosePauseMenu();
        } else if (!inMenu && selectedForeignIso) {
          playUiClick();
          setSelectedForeignIso(null);
        } else if (!inMenu && activeTab) {
          playUiClick();
          setActiveTab(null);
        } else if (!inMenu && !world.pendingEvent && !world.pendingElectionResult && !hasActiveOutcomeModal) {
          handleOpenPauseMenu();
        }
        return;
      }

      if (
        inMenu ||
        showPauseMenu ||
        showSettingsModal ||
        showSaveModal ||
        world.pendingEvent ||
        world.pendingElectionResult ||
        hasActiveOutcomeModal
      ) {
        return;
      }

      if (e.code === 'Space') {
        e.preventDefault();
        setWorld((prev) => {
          const nextPaused = !prev.paused;
          playPauseToggle(nextPaused);
          return { ...prev, paused: nextPaused };
        });
      } else if (e.key === '1') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 1 }));
      } else if (e.key === '2') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 2 }));
      } else if (e.key === '3') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 4 }));
      } else if (e.key === '4') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 8 }));
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    inMenu,
    showSettingsModal,
    showSaveModal,
    showPauseMenu,
    selectedForeignIso,
    activeTab,
    world.pendingEvent,
    world.pendingElectionResult,
    hasActiveOutcomeModal,
    handleOpenPauseMenu,
    handleClosePauseMenu,
  ]);

  // Start Screen handlers
  const handleMenuSelectNation = useCallback(
    (isoNum: string) => {
      setMenuNationIso(isoNum);
      focusOnNation(isoNum);
    },
    [focusOnNation]
  );

  const handleStartGame = useCallback(() => {
    clearHover();
    const isCareer = careerConfig.enabled;
    const effectiveRole: PlayerRole = isCareer ? 'opposition' : menuRole;
    const fresh = createInitialWorldState(
      menuNationIso,
      effectiveRole,
      isCareer ? careerConfig : undefined
    );
    fresh.paused = false;
    setWorld(fresh);
    setSelectedForeignIso(null);
    setIntelTargetIso(null);
    setDiplomacySubTab(undefined);
    setDiplomacyTargetIso(null);
    setActiveTab(isCareer ? 'politics' : 'overview');
    setPoliticsSubTab(isCareer ? 'elections' : undefined);
    setShowPauseMenu(false);
    setShowSettingsModal(false);
    setShowSaveModal(false);
    setMapMode('political');
    setInMenu(false);
    focusOnNation(menuNationIso, fresh.nations);
    const n = fresh.nations[menuNationIso];
    showToast(
      isCareer
        ? `Carriera Politica avviata in ${n?.name ?? ''}: elezioni tra 180 giorni!`
        : `Simulazione avviata: ${n?.name ?? ''} (${effectiveRole === 'government' ? 'Governo' : 'Opposizione'})`,
      'success'
    );
  }, [menuNationIso, menuRole, careerConfig, focusOnNation, showToast, clearHover]);

  // Map / Globe interaction handlers (referentially stable across 8x ticks)
  const handleGlobeSelectNation = useCallback(
    (isoNum: string) => {
      const currentWorld = worldRef.current;
      if (!currentWorld.nations[isoNum]) return;
      clearHover();
      playNationSelect();
      if (inMenuRef.current) {
        setMenuNationIso(isoNum);
        focusOnNation(isoNum);
        return;
      }
      if (isoNum === currentWorld.playerNationIso) {
        setSelectedForeignIso(null);
        setActiveTab((prev) => prev ?? 'overview');
        focusOnNation(isoNum);
      } else {
        setActiveTab(null);
        setSelectedForeignIso(isoNum);
        focusOnNation(isoNum);
      }
    },
    [focusOnNation, clearHover]
  );

  // Zero-stutter pointer-move tooltip handler: updates DOM transform directly without React re-renders
  const handleGlobeHover = useCallback(
    (isoNum: string | null, pos?: { x: number; y: number }, provinceName?: string | null) => {
      if (!isoNum || !pos) {
        if (hoveredIsoRef.current !== null) {
          hoveredIsoRef.current = null;
          setHoveredIso(null);
        }
        if (hoveredProvinceRef.current !== null) {
          hoveredProvinceRef.current = null;
          setHoveredProvince(null);
        }
        return;
      }

      const left = Math.round(Math.min(window.innerWidth - 252, pos.x + 16));
      const top = Math.round(Math.max(66, Math.min(window.innerHeight - 140, pos.y + 14)));
      hoverPosRef.current.x = left;
      hoverPosRef.current.y = top;

      if (tooltipRef.current) {
        tooltipRef.current.style.transform = `translate3d(${left}px, ${top}px, 0)`;
      }

      if (hoveredIsoRef.current !== isoNum) {
        hoveredIsoRef.current = isoNum;
        setHoveredIso(isoNum);
      }

      const nextProvince = provinceName ?? null;
      if (hoveredProvinceRef.current !== nextProvince) {
        hoveredProvinceRef.current = nextProvince;
        setHoveredProvince(nextProvince);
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
        return evaluateMandateProgress(res.state, false);
      });
      setTimeout(() => showToast(msg, passed ? 'success' : 'danger'), 0);
    },
    [showToast]
  );

  const handleOppositionAction = useCallback(
    (action: 'rally' | 'no_confidence' | 'media_campaign' | 'shadow_budget' | 'obstruction') => {
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = performOppositionAction(prev, action);
        msg = res.message;
        ok = res.ok;
        return evaluateMandateProgress(res.state, false);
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

  // Modulo 4 Advanced Diplomacy handlers
  const handleProposeDetailedTreaty = useCallback(
    (targetIso: string, treatyType: TreatyType) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = proposeDetailedTreaty(prev, targetIso, treatyType);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleRevokeTreaty = useCallback(
    (treatyId: string) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = revokeTreaty(prev, treatyId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'info' : 'warning'), 0);
    },
    [showToast]
  );

  const handleRenewTreaty = useCallback(
    (treatyId: string) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = renewTreaty(prev, treatyId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleHoldOfficialSummit = useCallback(
    (targetIso: string, track: SummitTrack) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = holdOfficialSummit(prev, targetIso, track);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleRespondDiplomaticProposal = useCallback(
    (proposalId: string, accept: boolean) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = respondToDiplomaticProposal(prev, proposalId, accept);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? (accept ? 'success' : 'info') : 'warning'), 0);
    },
    [showToast]
  );

  // Stable drawer & foreign-card navigation callbacks (prevent child re-renders on 8x ticks)
  const handleNavigateTab = useCallback((t: DrawerTab) => {
    setActiveTab(t);
  }, []);

  const handleInspectNationFromDrawer = useCallback(
    (iso: string) => {
      playNationSelect();
      setActiveTab(null);
      setSelectedForeignIso(iso);
      focusOnNation(iso);
    },
    [focusOnNation]
  );

  const handleFocusNationFromNews = useCallback(
    (iso: string) => {
      playNationSelect();
      if (iso !== worldRef.current.playerNationIso) {
        setActiveTab(null);
        setSelectedForeignIso(iso);
      }
      focusOnNation(iso);
    },
    [focusOnNation]
  );

  const handleCloseForeignCard = useCallback(() => {
    playUiClick();
    setSelectedForeignIso(null);
  }, []);

  const handleOpenIntelligenceFromCard = useCallback((iso: string) => {
    playUiClick();
    setSelectedForeignIso(null);
    setIntelTargetIso(iso);
    setActiveTab('intelligence');
  }, []);

  const handleOpenDiplomacyTreatyFromCard = useCallback((iso: string) => {
    playUiClick();
    setSelectedForeignIso(null);
    setDiplomacyTargetIso(iso);
    setDiplomacySubTab('treaties');
    setDiplomacyNavNonce((n) => n + 1);
    setActiveTab('diplomacy');
  }, []);

  const handleOpenDiplomacySummitFromCard = useCallback((iso: string) => {
    playUiClick();
    setSelectedForeignIso(null);
    setDiplomacyTargetIso(iso);
    setDiplomacySubTab('summits');
    setDiplomacyNavNonce((n) => n + 1);
    setActiveTab('diplomacy');
  }, []);

  const handleToggleCampaignPlank = useCallback(
    (plankId: CampaignPlankId) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = toggleCampaignPlank(prev, plankId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'info' : 'warning'), 0);
    },
    [showToast]
  );

  const handleExecuteCampaignAction = useCallback(
    (actionId: CampaignActionId) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = executeCampaignAction(prev, actionId);
        msg = res.message;
        ok = res.ok;
        return evaluateMandateProgress(res.state, false);
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleCallSnapElection = useCallback(() => {
    playUiClick();
    let msg = '';
    let ok = false;
    setWorld((prev) => {
      const res = callSnapElection(prev);
      msg = res.message;
      ok = res.ok;
      return res.state;
    });
    setTimeout(() => showToast(msg, ok ? 'warning' : 'danger'), 0);
  }, [showToast]);

  const handleContinueElectionResult = useCallback(() => {
    playUiClick();
    const won = worldRef.current.pendingElectionResult?.playerWon;
    setWorld((prev) =>
      evaluateMandateProgress(
        {
          ...prev,
          pendingElectionResult: null,
          paused: false,
        },
        false
      )
    );
    if (won) {
      showToast('Nuovo mandato avviato: controlla Governo e Promesse Elettorali!', 'success');
    }
  }, [showToast]);

  const handleContinueOutcome = useCallback(
    (action: 'continue' | 'transition') => {
      playUiClick();
      setWorld((prev) => acknowledgeInstitutionalOutcome(prev, action));
      showToast(
        action === 'transition'
          ? 'Sei passato all’Opposizione: ricostruisci consenso e prepara la rivincita!'
          : 'Simulazione ripresa.',
        'info'
      );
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

  // Compute HUD KPI breakdown lazily ONLY while hovering a HUD chip (zero overhead during 8x ticks!)
  const activeHudBreakdown = useMemo(() => {
    if (inMenu || !hoveredHudKpi) return null;
    return computeNationBreakdowns(world, playerNation.isoNum)[hoveredHudKpi];
  }, [inMenu, hoveredHudKpi, world, playerNation.isoNum]);

  const tickerNews = useMemo(() => world.news.slice(0, 5), [world.news]);

  // Intelligence handlers
  const handleSetIntelBudget = useCallback(
    (level: IntelBudgetLevel) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = setBudgetLevel(prev, prev.playerNationIso, level);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleSetIntelPosture = useCallback(
    (posture: CounterIntelPosture) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = setCounterIntelPosture(prev, prev.playerNationIso, posture);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleRunCounterIntelSweep = useCallback(() => {
    playUiClick();
    let msg = '';
    let ok = false;
    setWorld((prev) => {
      const res = runCounterIntelSweep(prev, prev.playerNationIso);
      msg = res.message;
      ok = res.ok;
      return res.state;
    });
    setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
  }, [showToast]);

  const handleRecruitAgent = useCallback(() => {
    playUiClick();
    let msg = '';
    let ok = false;
    setWorld((prev) => {
      const res = recruitAgent(prev, prev.playerNationIso);
      msg = res.message;
      ok = res.ok;
      return res.state;
    });
    setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
  }, [showToast]);

  const handleAssignAgent = useCallback(
    (targetIso: string, agentId: string) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = assignAgentToNetwork(prev, prev.playerNationIso, targetIso, agentId);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleExfiltrateNetwork = useCallback(
    (targetIso: string) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = exfiltrateNetwork(prev, prev.playerNationIso, targetIso);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'info' : 'warning'), 0);
    },
    [showToast]
  );

  const handleExploitDossier = useCallback(
    (targetIso: string) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = exploitDossier(prev, prev.playerNationIso, targetIso);
        msg = res.message;
        ok = res.ok;
        return res.state;
      });
      setTimeout(() => showToast(msg, ok ? 'success' : 'warning'), 0);
    },
    [showToast]
  );

  const handleLaunchCovertOp = useCallback(
    (targetIso: string, opType: CovertOpType) => {
      playUiClick();
      let msg = '';
      let ok = false;
      setWorld((prev) => {
        const res = launchCovertOperation(prev, prev.playerNationIso, targetIso, opType);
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
      playUiClick();
      setWorld((prev) => resolveCrisisChoice(prev, choiceId));
      showToast('Decisione di crisi applicata.', 'info');
    },
    [showToast]
  );

  // Save / Load handlers
  const handleSaveSlot = useCallback(
    async (slot: string) => {
      const res = await saveGameSlot(slot, worldRef.current);
      if (res.ok) {
        await refreshSaves();
        showToast(`Partita salvata nello slot "${slot}" su disco D:!`, 'success');
      } else {
        showToast(`Errore salvataggio: ${res.error ?? 'sconosciuto'}`, 'danger');
      }
    },
    [refreshSaves, showToast]
  );

  const handleLoadSlot = useCallback(
    async (slot: string) => {
      const res = await loadGameSlot(slot);
      if (res.ok && res.state) {
        // Hydrate legacy saves without politicians or Modulo 4 diplomacy cleanly
        const hydratedNations = Object.fromEntries(
          Object.entries(res.state.nations).map(([iso, n]) => [
            iso,
            n.politicians && n.politicians.length > 0
              ? n
              : { ...n, politicians: ensureNationPoliticians(n) },
          ])
        );
        const loaded = ensureWorldDiplomacy({
          ...res.state,
          nations: hydratedNations,
          paused: true,
        });
        setWorld(loaded);
        setSelectedForeignIso(null);
        setIntelTargetIso(null);
        setDiplomacySubTab(undefined);
        setDiplomacyTargetIso(null);
        setShowPauseMenu(false);
        setShowSettingsModal(false);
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

  const anyModalBlockingTooltip =
    showPauseMenu ||
    showSettingsModal ||
    showSaveModal ||
    Boolean(world.pendingElectionResult) ||
    hasActiveOutcomeModal;

  // Clear stale map hover tooltip whenever major overlays, inspected nation, or screen modes change
  useEffect(() => {
    clearHover();
  }, [selectedForeignIso, activeTab, inMenu, anyModalBlockingTooltip, clearHover]);

  const hoveredNation = !anyModalBlockingTooltip && hoveredIso ? world.nations[hoveredIso] : null;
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
      case 'intelligence':
        return 'Intelligence';
      case 'news':
        return 'Notizie';
      default:
        return '';
    }
  }, [activeTab]);

  const drawerIcon = useMemo(() => {
    const props = { size: 16, color: '#c8ae74' };
    switch (activeTab) {
      case 'overview':
        return <Activity {...props} />;
      case 'government':
        return <Briefcase {...props} />;
      case 'economy':
        return <BarChart3 {...props} />;
      case 'energy':
        return <Zap {...props} />;
      case 'politics':
        return <Scale {...props} />;
      case 'diplomacy':
        return <Globe2 {...props} />;
      case 'war':
        return <Swords {...props} />;
      case 'intelligence':
        return <Eye {...props} />;
      case 'news':
        return <Newspaper {...props} />;
      default:
        return null;
    }
  }, [activeTab]);

  const institutionalRisk = useMemo(
    () => (playerNation ? getInstitutionalRiskStatus(world, playerNation) : null),
    [world, playerNation]
  );
  const overviewWarning = Boolean(
    institutionalRisk &&
      (institutionalRisk.fiscalLevel === 'critical' || institutionalRisk.politicalLevel === 'critical')
  );
  const energyWarning = playerNation && playerNation.energyReserveRatio < 0.96;
  const politicsWarning =
    playerNation &&
    (playerNation.activeStrikes.length > 0 ||
      playerNation.unrestPct > 50 ||
      Math.max(0, playerNation.nextElectionDay - world.day) <= 180);
  const cabinetMods = useMemo(
    () => (playerNation ? computeCabinetModifiers(playerNation) : null),
    [playerNation]
  );
  const governmentWarning = Boolean(
    cabinetMods &&
      (cabinetMods.activeScandals > 0 || cabinetMods.filledMinistries < cabinetMods.totalMinistries)
  );
  const intelWarningStatus = useMemo(
    () => (playerNation ? getIntelWarningStatus(world, playerNation.isoNum) : null),
    [world, playerNation]
  );
  const intelligenceWarning = Boolean(intelWarningStatus?.hasWarning);
  const diplomacyProposals = world.diplomacy?.proposals;
  const pendingDiplomacyProposalsCount = useMemo(() => {
    if (!playerNation || !diplomacyProposals || diplomacyProposals.length === 0) return 0;
    let count = 0;
    for (let i = 0; i < diplomacyProposals.length; i++) {
      const p = diplomacyProposals[i];
      if (p.toIso === playerNation.isoNum && p.expiresDay > world.day) {
        count++;
      }
    }
    return count;
  }, [diplomacyProposals, playerNation, world.day]);
  const diplomacyWarning = pendingDiplomacyProposalsCount > 0;

  const fpsBadgeRight =
    !inMenu && inspectedNation && inspectedNation.isoNum !== playerNation.isoNum ? 356 : 14;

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
            graphicsSettings={settings.graphics}
            onFpsUpdate={handleFpsUpdate}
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
            graphicsSettings={settings.graphics}
            onFpsUpdate={handleFpsUpdate}
            onSelectNation={handleGlobeSelectNation}
            onHoverNation={handleGlobeHover}
          />
        )}
      </div>

      {/* Zero-Stutter Globe Hover Tooltip (DOM-ref GPU translate3d positioning) */}
      {hoveredNation && (
        <div
          ref={tooltipRef}
          className="globe-tooltip"
          style={{
            left: 0,
            top: 0,
            transform: `translate3d(${hoverPosRef.current.x}px, ${hoverPosRef.current.y}px, 0)`,
            willChange: 'transform',
          }}
        >
          <div className="tooltip-header">
            <FlagBadge iso2={hoveredNation.iso2} size={18} />
            <div>
              <div style={{ fontWeight: 700, fontSize: 13, color: '#ece7da' }}>{hoveredNation.name}</div>
              {hoveredProvince && (
                <div style={{ fontSize: 11, color: '#e0dcd0' }}>{hoveredProvince}</div>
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

      {/* Custom Dark Desktop Window Bar (only in Electron Windowed mode) */}
      {showDesktopTitlebar && (
        <div className="desktop-titlebar" onPointerEnter={clearHover}>
          <div className="desktop-titlebar-brand">
            <span className="desktop-titlebar-dot" />
            <span>GeoNexus 2026</span>
          </div>
          <div className="desktop-titlebar-controls">
            <button
              className="desktop-win-btn"
              onClick={() => void sendDesktopWindowControl('minimize')}
              title="Riduci a icona"
              aria-label="Riduci a icona"
            >
              <Minus size={13} />
            </button>
            <button
              className="desktop-win-btn"
              onClick={() => void sendDesktopWindowControl('toggleMaximize')}
              title="Ingrandisci / Ripristina"
              aria-label="Ingrandisci o ripristina finestra"
            >
              <Square size={11} />
            </button>
            <button
              className="desktop-win-btn desktop-win-btn--close"
              onClick={() => void sendDesktopWindowControl('close')}
              title="Chiudi"
              aria-label="Chiudi applicazione"
            >
              <X size={13} />
            </button>
          </div>
        </div>
      )}

      {/* Optional Live FPS Counter Pill */}
      {settings.graphics.showFps && (
        <div
          className="fps-badge num"
          aria-label="Contatore FPS"
          style={{
            position: 'fixed',
            top: `calc(var(--desktop-bar-h, 0px) + ${inMenu ? 14 : 68}px)`,
            right: fpsBadgeRight,
            zIndex: 42,
            pointerEvents: 'none',
            display: 'inline-flex',
            alignItems: 'center',
            gap: 6,
            padding: '4px 9px',
            borderRadius: 5,
            background: 'rgba(16, 21, 27, 0.92)',
            border: '1px solid rgba(200, 174, 116, 0.36)',
            color: '#ece7da',
            fontSize: 11.5,
            fontWeight: 700,
            letterSpacing: '0.03em',
            boxShadow: '0 4px 14px rgba(0, 0, 0, 0.45)',
          }}
        >
          <span
            ref={fpsDotRef}
            style={{
              width: 7,
              height: 7,
              borderRadius: '50%',
              background: '#6ea87d',
              flexShrink: 0,
            }}
          />
          <span ref={fpsValueRef}>
            {lastFpsSampleRef.current.value !== null
              ? `${lastFpsSampleRef.current.value} FPS`
              : '-- FPS'}
          </span>
        </div>
      )}

      {/* Start Screen vs In-Game HUD */}
      {inMenu ? (
        <StartScreen
          nations={world.nations}
          featuredIsos={FEATURED_NATIONS}
          selectedIso={menuNationIso}
          selectedRole={menuRole}
          careerConfig={careerConfig}
          saves={saves}
          audioMuted={settings.audio.muted}
          onToggleMute={handleToggleMute}
          onSelectNation={handleMenuSelectNation}
          onSelectRole={setMenuRole}
          onChangeCareerConfig={setCareerConfig}
          onStartGame={handleStartGame}
          onOpenLoadModal={handleOpenSaveModal}
          onOpenSettings={handleOpenAudioSettings}
          onOpenControls={handleOpenControlsSettings}
          onQuitGame={handleQuitGame}
        />
      ) : (
        <div className="app-shell">
          {/* Top Telemetry HUD */}
          <header className="top-hud" onPointerEnter={clearHover}>
            <div className="hud-left">
              <button
                className="hud-nation-btn"
                onClick={() => {
                  playUiClick();
                  setSelectedForeignIso(null);
                  focusOnNation(playerNation.isoNum);
                }}
                title="Centra la mappa sulla tua nazione"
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
                    {world.playerRole === 'government'
                      ? 'Governo'
                      : world.career?.enabled
                        ? `Carriera · ${getCareerRankMeta(world.career.rank).title}`
                        : 'Opposizione'}
                  </div>
                </div>
              </button>
            </div>

            <div className="hud-kpis" onMouseLeave={() => setHoveredHudKpi(null)}>
              {(
                [
                  {
                    id: 'gdp' as const,
                    label: 'PIL',
                    stateClass: '',
                    tab: 'economy' as const,
                    content: (
                      <>
                        {formatBillions(playerNation.gdpB)}{' '}
                        <small style={{ color: playerNation.gdpGrowthPct >= 0 ? '#74a882' : '#c76868' }}>
                          {playerNation.gdpGrowthPct >= 0 ? '+' : ''}
                          {playerNation.gdpGrowthPct.toFixed(1)}%
                        </small>
                      </>
                    ),
                  },
                  {
                    id: 'treasury' as const,
                    label: 'Cassa',
                    stateClass: playerNation.monthlyBalanceB < -4 ? 'state-warn' : '',
                    tab: 'economy' as const,
                    content: <>{formatBillions(playerNation.treasuryB)}</>,
                  },
                  {
                    id: 'debtSpread' as const,
                    label: 'Debito / Spread',
                    stateClass: playerNation.spreadBps > 220 ? 'state-danger' : '',
                    tab: 'economy' as const,
                    content: (
                      <>
                        {playerNation.debtToGdpPct.toFixed(0)}%{' '}
                        <small style={{ color: playerNation.spreadBps > 200 ? '#e07b7b' : '#9bc0db' }}>
                          {Math.round(playerNation.spreadBps)}
                        </small>
                      </>
                    ),
                  },
                  {
                    id: 'energy' as const,
                    label: 'Energia',
                    stateClass: energyWarning ? 'state-danger' : 'state-ok',
                    tab: 'energy' as const,
                    content: <>{Math.round(playerNation.energyReserveRatio * 100)}%</>,
                  },
                  {
                    id: 'approval' as const,
                    label: 'Consenso',
                    stateClass:
                      playerNation.approvalPct < 38
                        ? 'state-danger'
                        : playerNation.approvalPct < 48
                          ? 'state-warn'
                          : 'state-ok',
                    tab: 'politics' as const,
                    content: <>{Math.round(playerNation.approvalPct)}%</>,
                  },
                ] as const
              ).map((chip) => {
                const isOpen = hoveredHudKpi === chip.id && activeHudBreakdown !== null;
                return (
                  <div
                    key={chip.id}
                    className={`hud-kpi-chip clickable ${chip.stateClass} ${isOpen ? 'is-inspected' : ''}`}
                    onMouseEnter={() => setHoveredHudKpi(chip.id)}
                    onFocus={() => setHoveredHudKpi(chip.id)}
                    onBlur={() => setHoveredHudKpi((prev) => (prev === chip.id ? null : prev))}
                    onClick={() => {
                      playUiClick();
                      setHoveredHudKpi(null);
                      setSelectedForeignIso(null);
                      setActiveTab(chip.tab);
                    }}
                    role="button"
                    tabIndex={0}
                    style={{ cursor: 'pointer', position: 'relative' }}
                  >
                    <span className="kpi-label">{chip.label}</span>
                    <span className="kpi-value num">{chip.content}</span>

                    {isOpen && activeHudBreakdown && (
                      <div className="hud-kpi-popover" onClick={(e) => e.stopPropagation()}>
                        <div className="hud-kpi-popover-head">
                          <span className="hud-kpi-popover-title">{activeHudBreakdown.title}</span>
                          <span className="hud-kpi-popover-val num">{activeHudBreakdown.summaryValue}</span>
                        </div>
                        {activeHudBreakdown.subtitle && (
                          <div className="hud-kpi-popover-sub num">{activeHudBreakdown.subtitle}</div>
                        )}
                        <div className="hud-kpi-popover-list">
                          {activeHudBreakdown.factors.map((f) => (
                            <div key={f.label} className="hud-kpi-popover-row">
                              <span className="hud-kpi-popover-label">{f.label}</span>
                              <span className={`hud-kpi-popover-delta num tone-${f.tone}`}>
                                {f.formatted}
                              </span>
                            </div>
                          ))}
                        </div>
                        <div className="hud-kpi-popover-foot">Clicca per aprire la scheda</div>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>

            <div className="hud-right">
              <div
                className={`hud-date-box num ${world.paused ? 'is-paused' : ''}`}
                title={world.paused ? 'Simulazione in pausa — premi Play o Spazio per riprendere' : `Velocità ${world.speed}x attiva`}
              >
                <span>{formatSimDate(world.day)}</span>
                {world.paused && <span className="hud-pause-pill">IN PAUSA</span>}
              </div>
              <div className={`speed-controls ${world.paused ? 'is-paused' : ''}`}>
                <button
                  className={`speed-btn ${world.paused ? 'paused' : ''}`}
                  title={world.paused ? 'Riprendi simulazione (Spazio)' : 'Metti in pausa (Spazio)'}
                  aria-label={world.paused ? 'Riprendi simulazione' : 'Metti in pausa'}
                  onClick={() =>
                    setWorld((prev) => {
                      const nextPaused = !prev.paused;
                      playPauseToggle(nextPaused);
                      return { ...prev, paused: nextPaused };
                    })
                  }
                >
                  {world.paused ? <Play size={13} /> : <Pause size={13} />}
                </button>
                {([1, 2, 4, 8] as const).map((spd) => (
                  <button
                    key={spd}
                    className={`speed-btn num ${
                      world.speed === spd
                        ? world.paused
                          ? 'selected-paused'
                          : 'active'
                        : ''
                    }`}
                    title={
                      world.paused
                        ? `Preseleziona velocità ${spd}x (resta in pausa finché non premi Play o Spazio)`
                        : `Velocità ${spd}x`
                    }
                    onClick={() => {
                      playUiClick();
                      setWorld((prev) => ({ ...prev, speed: spd }));
                    }}
                  >
                    {spd}x
                  </button>
                ))}
              </div>
              <button
                className="btn btn-ghost"
                style={{ padding: '6px 9px' }}
                onClick={() => {
                  playUiClick();
                  setShowSaveModal(true);
                }}
                title="Salva / Carica Partita"
              >
                <Save size={14} />
                Salva
              </button>
              <button
                className="btn btn-secondary"
                style={{ padding: '6px 10px' }}
                onClick={handleOpenPauseMenu}
                title="Menu di Pausa, Impostazioni & Comandi (Esc)"
              >
                <Menu size={14} />
                Menu
              </button>
            </div>
          </header>

          {/* Left Navigation Rail */}
          <nav className="nav-rail" onPointerEnter={clearHover}>
            {[
              { id: 'overview' as const, label: 'Stato', icon: <Activity size={18} />, alert: overviewWarning },
              { id: 'government' as const, label: 'Governo', icon: <Briefcase size={18} />, alert: governmentWarning },
              { id: 'economy' as const, label: 'Economia', icon: <BarChart3 size={18} />, alert: false },
              { id: 'energy' as const, label: 'Energia', icon: <Zap size={18} />, alert: energyWarning },
              { id: 'politics' as const, label: 'Politica', icon: <Scale size={18} />, alert: politicsWarning },
              {
                id: 'diplomacy' as const,
                label: 'Mondo',
                icon: <Globe2 size={18} />,
                alert: diplomacyWarning,
                title:
                  pendingDiplomacyProposalsCount > 0
                    ? `Mondo — ${pendingDiplomacyProposalsCount} propost${
                        pendingDiplomacyProposalsCount === 1 ? 'a' : 'e'
                      } diplomatic${pendingDiplomacyProposalsCount === 1 ? 'a' : 'he'} in arrivo`
                    : 'Mondo, Trattati & Vertici',
              },
              { id: 'war' as const, label: 'Guerra', icon: <Swords size={18} />, alert: playerNation.atWarWith.length > 0 },
              { id: 'intelligence' as const, label: 'Intelligence', icon: <Eye size={18} />, alert: intelligenceWarning },
              { id: 'news' as const, label: 'Notizie', icon: <Newspaper size={18} />, alert: false },
            ].map((item) => {
              const isActive = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  className={`nav-rail-btn ${isActive ? 'active' : ''}`}
                  title={'title' in item ? item.title : item.label}
                  onClick={() => {
                    playUiClick();
                    setSelectedForeignIso(null);
                    if (item.id === 'diplomacy') {
                      setDiplomacySubTab(undefined);
                    }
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
            <aside className="command-drawer" onPointerEnter={clearHover}>
              <div className="drawer-header">
                <div className="drawer-title-group">
                  {drawerIcon}
                  <h2 style={{ margin: 0, fontSize: 15, fontWeight: 700, color: '#ece7da' }}>
                    {drawerTitle}
                  </h2>
                </div>
                <button
                  className="btn btn-ghost"
                  style={{ padding: 5 }}
                  onClick={() => {
                    playUiClick();
                    setActiveTab(null);
                  }}
                  title="Nascondi pannello per esplorare la mappa"
                >
                  <X size={15} />
                </button>
              </div>
              <div className="drawer-body">
                {activeTab === 'overview' && (
                  <OverviewPanel
                    world={world}
                    nation={playerNation}
                    onNavigateTab={handleNavigateTab}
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
                    initialSubTab={politicsSubTab}
                    getVoteForecast={forecastLawVote}
                    onProposeLaw={handleProposeLaw}
                    onOppositionAction={handleOppositionAction}
                    onToggleCampaignPlank={handleToggleCampaignPlank}
                    onExecuteCampaignAction={handleExecuteCampaignAction}
                    onCallSnapElection={handleCallSnapElection}
                  />
                )}
                {activeTab === 'war' && (
                  <WarPanel
                    world={world}
                    player={playerNation}
                    onDirective={handleWarDirective}
                    onPriority={handleWarPriority}
                    onTreaty={handleWarTreaty}
                    onInspectNation={handleInspectNationFromDrawer}
                  />
                )}
                {activeTab === 'intelligence' && (
                  <IntelligencePanel
                    world={world}
                    nation={playerNation}
                    initialTargetIso={intelTargetIso}
                    onSetBudgetLevel={handleSetIntelBudget}
                    onSetCounterIntelPosture={handleSetIntelPosture}
                    onRunCounterIntelSweep={handleRunCounterIntelSweep}
                    onRecruitAgent={handleRecruitAgent}
                    onAssignAgent={handleAssignAgent}
                    onExfiltrateNetwork={handleExfiltrateNetwork}
                    onExploitDossier={handleExploitDossier}
                    onLaunchCovertOp={handleLaunchCovertOp}
                    onInspectNation={handleInspectNationFromDrawer}
                  />
                )}
                {activeTab === 'diplomacy' && (
                  <DiplomacyPanel
                    world={world}
                    player={playerNation}
                    initialSubTab={diplomacySubTab}
                    initialTargetIso={diplomacyTargetIso}
                    navNonce={diplomacyNavNonce}
                    onInspectNation={handleInspectNationFromDrawer}
                    onDiplomaticAction={handleDiplomaticAction}
                    onProposeTreaty={handleProposeDetailedTreaty}
                    onRevokeTreaty={handleRevokeTreaty}
                    onRenewTreaty={handleRenewTreaty}
                    onHoldSummit={handleHoldOfficialSummit}
                    onRespondProposal={handleRespondDiplomaticProposal}
                  />
                )}
                {activeTab === 'news' && (
                  <NewsPanel
                    news={world.news}
                    onFocusNation={handleFocusNationFromNews}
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
              onClose={handleCloseForeignCard}
              onDiplomaticAction={handleDiplomaticAction}
              onHoldSummit={handleHoldOfficialSummit}
              onLaunchCovertOp={handleLaunchCovertOp}
              onOpenIntelligence={handleOpenIntelligenceFromCard}
              onOpenDiplomacyTreaty={handleOpenDiplomacyTreatyFromCard}
              onOpenDiplomacySummit={handleOpenDiplomacySummitFromCard}
            />
          )}

          {/* Bottom-Right Map Mode & Projection Switcher */}
          <div className="map-mode-dock" onPointerEnter={clearHover}>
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
                  onClick={() => {
                    playUiClick();
                    clearHover();
                    setMapView('hoi4');
                  }}
                  title="Mappa tattica piana stile Hearts of Iron IV"
                >
                  <MapIcon size={13} />
                  <span>Mappa</span>
                </button>
                <button
                  className={`map-mode-btn ${mapView === 'globe3d' ? 'active' : ''}`}
                  onClick={() => {
                    playUiClick();
                    clearHover();
                    setMapView('globe3d');
                  }}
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
                  onChange={(e) => {
                    playUiClick();
                    setMapMode(e.target.value as MapMode);
                  }}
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

          {/* Bottom Breaking News Ticker (Multi-news strip — Issue #29) */}
          <footer className="news-ticker" onPointerEnter={clearHover}>
            <div className="ticker-label">LIVE</div>
            <div className="ticker-viewport">
              {tickerNews.map((item, idx) => (
                <React.Fragment key={item.id}>
                  <button
                    type="button"
                    className={`ticker-item severity-${item.severity}`}
                    title={`${item.title} — ${item.body}`}
                    onClick={() => {
                      playUiClick();
                      setSelectedForeignIso(null);
                      setActiveTab('news');
                    }}
                  >
                    <span className={`ticker-dot severity-${item.severity}`} />
                    <span className="ticker-date num">[{item.dateStr}]</span>
                    <span className="ticker-title">{item.title}</span>
                  </button>
                  {idx < tickerNews.length - 1 && (
                    <span className="ticker-sep" aria-hidden="true">•</span>
                  )}
                </React.Fragment>
              ))}
            </div>
          </footer>
        </div>
      )}

      {/* Toast Feedback */}
      {toast && (
        <div
          style={{
            position: 'fixed',
            top: 'calc(var(--desktop-bar-h, 0px) + 70px)',
            left: '50%',
            transform: 'translateX(-50%)',
            zIndex: 98,
            padding: '9px 16px',
            borderRadius: 10,
            background:
              toast.tone === 'success'
                ? 'rgba(34, 52, 40, 0.96)'
                : toast.tone === 'danger'
                  ? 'rgba(66, 30, 32, 0.96)'
                  : toast.tone === 'warning'
                    ? 'rgba(64, 50, 28, 0.96)'
                    : 'rgba(22, 26, 32, 0.96)',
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
      {!inMenu && world.pendingEvent && !world.pendingElectionResult && !hasActiveOutcomeModal && (
        <CrisisModal event={world.pendingEvent} onChoose={handleResolveCrisis} />
      )}

      {/* Mandate Victory / Institutional Crisis Outcome Modal */}
      {!inMenu && world.gameOutcome && !world.gameOutcome.acknowledged && !world.pendingElectionResult && (
        <OutcomeModal
          outcome={world.gameOutcome}
          onContinue={handleContinueOutcome}
          onReturnToMenu={handleReturnToMainMenu}
        />
      )}

      {/* Election Night Results Modal */}
      {!inMenu && world.pendingElectionResult && (
        <ElectionResultModal
          report={world.pendingElectionResult}
          nation={playerNation}
          career={world.career}
          onContinue={handleContinueElectionResult}
        />
      )}

      {/* In-Game Pause Menu Modal */}
      {!inMenu && showPauseMenu && (
        <PauseMenuModal
          nationName={playerNation.name}
          nationIso2={playerNation.iso2}
          dateStr={formatSimDate(world.day)}
          playerRole={world.playerRole}
          savesCount={saves.length}
          onResume={handleClosePauseMenu}
          onOpenSaveLoad={handleOpenSaveModal}
          onOpenSettings={handleOpenAudioSettings}
          onOpenControls={handleOpenControlsSettings}
          onReturnToMainMenu={handleReturnToMainMenu}
          onQuitGame={handleQuitGame}
        />
      )}

      {/* Settings & Controls Modal (accessible from Main Menu and Pause Menu) */}
      {showSettingsModal && (
        <SettingsModal
          settings={settings}
          initialTab={settingsInitialTab}
          onChangeSettings={handleChangeSettings}
          onResetDefaults={handleResetSettings}
          onClose={handleCloseSettingsModal}
        />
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
          onReturnToMenu={inMenu ? undefined : handleReturnToMainMenu}
          onClose={handleCloseSaveModal}
        />
      )}
    </div>
  );
}
