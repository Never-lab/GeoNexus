import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  BarChart3,
  Briefcase,
  Globe2,
  Landmark,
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
import { DiplomacyPanel } from './components/DiplomacyPanel';
import { WarPanel } from './components/WarPanel';
import { NewsPanel } from './components/NewsPanel';
import { ForeignNationCard } from './components/ForeignNationCard';
import { CrisisModal } from './components/CrisisModal';
import { SaveLoadModal } from './components/SaveLoadModal';
import { PauseMenuModal } from './components/PauseMenuModal';
import { SettingsModal, SettingsTab } from './components/SettingsModal';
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
      const map = nationsMap ?? world.nations;
      const target = map[isoNum];
      if (!target) return;
      setFocusTarget((prev) => ({
        lat: target.lat,
        lon: target.lon,
        nonce: (prev?.nonce ?? 0) + 1,
      }));
    },
    [world.nations, clearHover]
  );

  // Pause Menu open / close with clean automatic simulation pause & restore
  const handleOpenPauseMenu = useCallback(() => {
    if (showPauseMenu) return;
    clearHover();
    wasPausedBeforePauseMenuRef.current = world.paused;
    setWorld((prev) => (prev.paused ? prev : { ...prev, paused: true }));
    setShowPauseMenu(true);
    playPauseToggle(true);
  }, [showPauseMenu, world.paused, clearHover]);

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

  const handleReturnToMainMenu = useCallback(() => {
    clearHover();
    setShowPauseMenu(false);
    setShowSaveModal(false);
    setShowSettingsModal(false);
    setSelectedForeignIso(null);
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

  // Reset FPS readout when switching renderers or toggling FPS counter
  useEffect(() => {
    lastFpsSampleRef.current = { value: null, ts: 0 };
    if (fpsValueRef.current) {
      fpsValueRef.current.textContent = '-- FPS';
    }
  }, [mapView, settings.graphics.showFps]);

  // Simulation heartbeat
  useEffect(() => {
    if (
      inMenu ||
      world.paused ||
      world.pendingEvent ||
      showSaveModal ||
      showPauseMenu ||
      showSettingsModal
    ) {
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
  }, [
    inMenu,
    world.paused,
    world.speed,
    world.pendingEvent,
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
        } else if (!inMenu && !world.pendingEvent) {
          handleOpenPauseMenu();
        }
        return;
      }

      if (inMenu || showPauseMenu || showSettingsModal || showSaveModal || world.pendingEvent) {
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
        setWorld((prev) => ({ ...prev, speed: 1, paused: false }));
      } else if (e.key === '2') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 2, paused: false }));
      } else if (e.key === '3') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 4, paused: false }));
      } else if (e.key === '4') {
        playUiClick();
        setWorld((prev) => ({ ...prev, speed: 8, paused: false }));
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
    const fresh = createInitialWorldState(menuNationIso, menuRole);
    fresh.paused = false;
    setWorld(fresh);
    setSelectedForeignIso(null);
    setActiveTab(null);
    setShowPauseMenu(false);
    setShowSettingsModal(false);
    setShowSaveModal(false);
    setMapMode('political');
    setInMenu(false);
    focusOnNation(menuNationIso, fresh.nations);
    const n = fresh.nations[menuNationIso];
    showToast(
      `Simulazione avviata: ${n?.flag ?? ''} ${n?.name ?? ''} (${menuRole === 'government' ? 'Governo' : 'Opposizione'})`,
      'success'
    );
  }, [menuNationIso, menuRole, focusOnNation, showToast, clearHover]);

  // Map / Globe interaction handlers
  const handleGlobeSelectNation = useCallback(
    (isoNum: string) => {
      if (!world.nations[isoNum]) return;
      clearHover();
      playNationSelect();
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
    [inMenu, world.nations, world.playerNationIso, focusOnNation, clearHover]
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
      playUiClick();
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

  const anyModalBlockingTooltip = showPauseMenu || showSettingsModal || showSaveModal;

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
          saves={saves}
          audioMuted={settings.audio.muted}
          onToggleMute={handleToggleMute}
          onSelectNation={handleMenuSelectNation}
          onSelectRole={setMenuRole}
          onStartGame={handleStartGame}
          onOpenLoadModal={() => setShowSaveModal(true)}
          onOpenSettings={() => handleOpenSettings('audio')}
          onOpenControls={() => handleOpenSettings('controls')}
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
                    {world.playerRole === 'government' ? 'Governo' : 'Opposizione'}
                  </div>
                </div>
              </button>
            </div>

            <div className="hud-kpis">
              <div
                className="hud-kpi-chip"
                onClick={() => {
                  playUiClick();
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
                  playUiClick();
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
                  playUiClick();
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
                  playUiClick();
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
                  playUiClick();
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
                    className={`speed-btn num ${!world.paused && world.speed === spd ? 'active' : ''}`}
                    onClick={() => {
                      playUiClick();
                      setWorld((prev) => ({ ...prev, speed: spd, paused: false }));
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
                    playUiClick();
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
            <aside className="command-drawer" onPointerEnter={clearHover}>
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
                      playNationSelect();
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
                      playNationSelect();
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
              onClose={() => {
                playUiClick();
                setSelectedForeignIso(null);
              }}
              onDiplomaticAction={handleDiplomaticAction}
              onMinisterialMission={handleMinisterialMission}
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

          {/* Bottom Breaking News Ticker */}
          <footer className="news-ticker" onPointerEnter={clearHover}>
            <div className="ticker-label">LIVE</div>
            <div className="ticker-viewport">
              {world.news[0] && (
                <button
                  className={`ticker-item severity-${world.news[0].severity}`}
                  onClick={() => {
                    playUiClick();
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
      {!inMenu && world.pendingEvent && (
        <CrisisModal event={world.pendingEvent} onChoose={handleResolveCrisis} />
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
          onOpenSaveLoad={() => setShowSaveModal(true)}
          onOpenSettings={() => handleOpenSettings('audio')}
          onOpenControls={() => handleOpenSettings('controls')}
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
          onClose={() => setShowSettingsModal(false)}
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
          onClose={() => setShowSaveModal(false)}
        />
      )}
    </div>
  );
}
