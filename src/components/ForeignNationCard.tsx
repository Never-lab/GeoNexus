import React, { useEffect, useMemo, useState } from 'react';
import {
  Ban,
  Briefcase,
  Clock,
  Eye,
  FileCheck2,
  FileSearch,
  Flame,
  Globe2,
  Handshake,
  HeartHandshake,
  Inbox,
  Landmark,
  Network,
  Shield,
  Sparkles,
  Swords,
  Users,
  X,
  Zap,
} from 'lucide-react';
import { CovertOpType, Nation, SanctionInstrument, SummitTrack, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { BLOC_LABEL, instrumentsFrom, SANCTION_INSTRUMENTS } from '../engine/systems';
import {
  DOSSIER_TIER_LABELS_IT,
  computeCovertOpPreview,
  ensureWorldIntelligence,
} from '../engine/intelligence';
import {
  SUMMIT_TRACKS,
  SUMMIT_TRACK_ORDER,
  TREATY_CATALOG,
  ensureWorldDiplomacy,
  getIncomingProposals,
  getSummitCooldownRemaining,
  getSummitOfficial,
  getTreatiesBetween,
} from '../engine/diplomacyAdvanced';
import { findWar, playerFrontProgress, WAR_DECLARE_COST } from '../engine/war';
import { getCabinetMap, getHeadOfGovernment } from '../data/politicians';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

const SANCTION_LABEL: Record<SanctionInstrument, string> = {
  trade: 'Comm.',
  finance: 'Finanza',
  energy: 'Energia',
};

interface ForeignNationCardProps {
  world: WorldState;
  player: Nation;
  target: Nation;
  onClose: () => void;
  onDiplomaticAction: (
    targetIso: string,
    action:
      | 'improve'
      | 'denounce'
      | 'trade_deal'
      | 'energy_deal'
      | 'alliance_request'
      | 'sanction'
      | 'lift_sanction'
      | 'aid'
      | 'declare_war'
      | 'propose_peace'
      | 'push_eu_federation',
    instruments?: SanctionInstrument[]
  ) => void;
  onMinisterialMission?: (
    targetIso: string,
    ministryId: 'foreign' | 'economy' | 'energy' | 'defense'
  ) => void;
  onHoldSummit?: (targetIso: string, track: SummitTrack) => void;
  onLaunchCovertOp?: (targetIso: string, opType: CovertOpType) => void;
  onOpenIntelligence?: (targetIso: string) => void;
  onOpenDiplomacyTreaty?: (targetIso: string) => void;
  onOpenDiplomacySummit?: (targetIso: string) => void;
}

const ForeignNationCardInner: React.FC<ForeignNationCardProps> = ({
  world,
  player,
  target,
  onClose,
  onDiplomaticAction,
  onHoldSummit,
  onLaunchCovertOp,
  onOpenIntelligence,
  onOpenDiplomacyTreaty,
  onOpenDiplomacySummit,
}) => {
  const rel = Math.round(player.relations[target.isoNum] ?? 0);
  const atWar = player.atWarWith.includes(target.isoNum);
  const war = atWar ? findWar(world, player.isoNum, target.isoNum) : undefined;
  const front = war ? playerFrontProgress(war, player.isoNum) : 0;
  const holder = target.controllerIso && target.controllerIso !== target.isoNum
    ? world.nations[target.controllerIso]
    : undefined;
  const hasTrade = player.tradePartners.includes(target.isoNum);
  const hasEnergy = player.energyPartners.includes(target.isoNum);
  const isSanctioned = player.sanctionsAgainst.includes(target.isoNum);
  const activeInstruments = instrumentsFrom(player, target.isoNum);
  const openInstruments = SANCTION_INSTRUMENTS.filter((item) => !activeInstruments.includes(item));
  const canGovAct = world.playerRole === 'government';
  const bothEU = player.alliances.includes('UE') && target.alliances.includes('UE');
  const foreignLeader = useMemo(() => getHeadOfGovernment(target), [target]);
  const foreignCab = useMemo(() => getCabinetMap(target), [target]);
  const keyCounterparts = useMemo(
    () =>
      [
        { label: 'Esteri', pol: foreignCab.foreign },
        { label: 'Economia', pol: foreignCab.economy },
        { label: 'Difesa', pol: foreignCab.defense },
      ].filter((x) => Boolean(x.pol)),
    [foreignCab]
  );

  const effectiveDipWorld = useMemo(
    () => (world.diplomacy ? world : ensureWorldDiplomacy(world)),
    [world]
  );
  const bilateralTreaties = useMemo(
    () => getTreatiesBetween(effectiveDipWorld, player.isoNum, target.isoNum),
    [effectiveDipWorld, player.isoNum, target.isoNum]
  );
  const incomingProposalsFromTarget = useMemo(
    () =>
      getIncomingProposals(effectiveDipWorld, player.isoNum).filter(
        (p) => p.fromIso === target.isoNum
      ),
    [effectiveDipWorld, player.isoNum, target.isoNum]
  );

  const showIntelSection =
    player.isMajor && canGovAct && target.occupation !== 'annexed';
  const effectiveIntelWorld = useMemo(
    () =>
      showIntelSection
        ? world.intelligence
          ? world
          : ensureWorldIntelligence(world)
        : null,
    [showIntelSection, world]
  );
  const playerAgency = effectiveIntelWorld?.intelligence?.agencies[player.isoNum];
  const targetNetwork = playerAgency?.networks[target.isoNum];
  const targetDossier = playerAgency?.dossiers[target.isoNum];
  const infiltratePreview = useMemo(
    () =>
      showIntelSection && effectiveIntelWorld
        ? computeCovertOpPreview(
            effectiveIntelWorld,
            player.isoNum,
            target.isoNum,
            'infiltrate_network'
          )
        : null,
    [showIntelSection, effectiveIntelWorld, player.isoNum, target.isoNum]
  );
  const extractPreview = useMemo(
    () =>
      showIntelSection && effectiveIntelWorld
        ? computeCovertOpPreview(
            effectiveIntelWorld,
            player.isoNum,
            target.isoNum,
            'extract_dossier'
          )
        : null,
    [showIntelSection, effectiveIntelWorld, player.isoNum, target.isoNum]
  );

  const hasIntelTab = Boolean(showIntelSection && playerAgency);
  const [cardTab, setCardTab] = useState<'overview' | 'diplomacy' | 'intel'>('overview');

  useEffect(() => {
    setCardTab('overview');
  }, [target.isoNum]);

  useEffect(() => {
    if (cardTab === 'intel' && !hasIntelTab) {
      setCardTab('overview');
    }
  }, [cardTab, hasIntelTab]);

  return (
    <aside
      className={`foreign-inspector-card${atWar ? ' is-at-war' : ''}`}
      aria-label={`Scheda ${target.name}`}
    >
      {/* Sticky Header + Relations + Tab Bar */}
      <div className="foreign-inspector-top">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 8 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 9, minWidth: 0 }}>
            <FlagBadge iso2={target.iso2} size={24} />
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 16, fontWeight: 700, color: '#ece7da', lineHeight: 1.18 }}>
                {target.name}
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--text-secondary)', marginTop: 2, lineHeight: 1.3 }}>
                {target.capital} · {target.governmentType}
                {target.bloc ? ` · ${BLOC_LABEL[target.bloc]}` : ''}
                {holder
                  ? ` · ${target.occupation === 'annexed' ? 'Territorio di' : 'Occupato da'} ${holder.name}`
                  : ''}
              </div>
            </div>
          </div>
          <button
            className="btn btn-ghost"
            style={{ padding: 4, flexShrink: 0 }}
            onClick={onClose}
            aria-label={`Chiudi scheda ${target.name}`}
          >
            <X size={15} />
          </button>
        </div>

        {/* Always-visible Relations Bar */}
        <div
          style={{
            padding: '7px 10px',
            borderRadius: 6,
            background: 'rgba(13, 17, 21, 0.78)',
            border: '1px solid rgba(154, 165, 177, 0.16)',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5 }}>
            <span style={{ color: 'var(--text-secondary)' }}>Relazioni con {player.name}</span>
            <span
              className="num"
              style={{
                fontWeight: 700,
                color: atWar ? '#e07b7b' : rel >= 35 ? '#84c294' : rel >= -10 ? '#d2dae2' : '#e08d8d',
              }}
            >
              {atWar
                ? `IN GUERRA · fronte ${front > 0 ? '+' : ''}${Math.round(front)}`
                : `${rel >= 0 ? '+' : ''}${rel} / 100`}
            </span>
          </div>
          <div style={{ height: 5, borderRadius: 2, background: 'rgba(154,165,177,0.18)', marginTop: 5, overflow: 'hidden' }}>
            <div
              style={{
                width: `${Math.max(2, Math.min(100, (rel + 100) / 2))}%`,
                height: '100%',
                background: atWar ? '#c25d5d' : rel >= 30 ? '#6ea87d' : rel >= -15 ? '#7d9cb5' : '#c98856',
              }}
            />
          </div>
        </div>

        {/* Compact Section Tabs */}
        <div
          role="tablist"
          aria-label={`Sezioni scheda ${target.name}`}
          className={`foreign-inspector-tabs${hasIntelTab ? '' : ' cols-2'}`}
        >
          <button
            type="button"
            role="tab"
            aria-selected={cardTab === 'overview'}
            className={`foreign-inspector-tab${cardTab === 'overview' ? ' active' : ''}`}
            onClick={() => setCardTab('overview')}
          >
            <Globe2 size={12} /> Stato
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={cardTab === 'diplomacy'}
            className={`foreign-inspector-tab${cardTab === 'diplomacy' ? ' active' : ''}`}
            onClick={() => setCardTab('diplomacy')}
          >
            <Handshake size={12} /> Diplomazia
            {incomingProposalsFromTarget.length > 0 && (
              <span className="foreign-inspector-tab-dot" title="Proposta diplomatica in arrivo" />
            )}
          </button>
          {hasIntelTab && (
            <button
              type="button"
              role="tab"
              aria-selected={cardTab === 'intel'}
              className={`foreign-inspector-tab${cardTab === 'intel' ? ' active' : ''}`}
              onClick={() => setCardTab('intel')}
            >
              <Eye size={12} /> Intelligence
            </button>
          )}
        </div>
      </div>

      {/* Scrollable Tab Content */}
      <div className="foreign-inspector-content">
        {cardTab === 'overview' && (
          <>
            {/* Foreign Leadership & Key Counterparts Dossier */}
            {foreignLeader && (
              <div
                style={{
                  padding: '9px 10px',
                  borderRadius: 6,
                  background: 'rgba(13, 17, 21, 0.72)',
                  border: '1px solid rgba(200, 174, 116, 0.24)',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
                  <PoliticianPortrait politician={foreignLeader} iso2={target.iso2} size={46} />
                  <div style={{ minWidth: 0, flex: 1 }}>
                    <div
                      style={{
                        fontSize: 10,
                        fontWeight: 700,
                        textTransform: 'uppercase',
                        letterSpacing: '0.05em',
                        color: '#c8ae74',
                      }}
                    >
                      {foreignLeader.roleTitle}
                    </div>
                    <div
                      style={{
                        fontSize: 13.5,
                        fontWeight: 700,
                        color: '#ece7da',
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                      }}
                    >
                      {foreignLeader.firstName} {foreignLeader.lastName}
                    </div>
                    <div
                      style={{
                        fontSize: 11,
                        color: 'var(--text-secondary)',
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                      }}
                    >
                      {foreignLeader.ideologyLabel} · {foreignLeader.age} anni
                    </div>
                  </div>
                </div>

                {keyCounterparts.length > 0 && (
                  <div
                    style={{
                      display: 'grid',
                      gridTemplateColumns: `repeat(${keyCounterparts.length}, minmax(0, 1fr))`,
                      gap: 6,
                      marginTop: 8,
                      paddingTop: 7,
                      borderTop: '1px solid rgba(154,165,177,0.14)',
                    }}
                  >
                    {keyCounterparts.map(({ label, pol }) =>
                      pol ? (
                        <div
                          key={label}
                          style={{
                            minWidth: 0,
                            display: 'flex',
                            alignItems: 'center',
                            gap: 5,
                            background: 'rgba(24, 29, 36, 0.78)',
                            padding: '5px 6px',
                            borderRadius: 4,
                          }}
                          title={`${pol.roleTitle}: ${pol.firstName} ${pol.lastName} (Comp. ${pol.competence})`}
                        >
                          <PoliticianPortrait politician={pol} size={22} rounded={3} />
                          <div style={{ minWidth: 0 }}>
                            <div style={{ fontSize: 9.5, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
                              {label}
                            </div>
                            <div
                              style={{
                                fontSize: 10.5,
                                fontWeight: 600,
                                color: '#ece7da',
                                whiteSpace: 'nowrap',
                                overflow: 'hidden',
                                textOverflow: 'ellipsis',
                              }}
                            >
                              {pol.lastName}
                            </div>
                          </div>
                        </div>
                      ) : null
                    )}
                  </div>
                )}
              </div>
            )}

            {/* Core Foreign Telemetry */}
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: 7 }}>
              <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.16)', borderRadius: 6, padding: '8px 10px' }}>
                <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>PIL & Crescita</div>
                <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
                  {formatBillions(target.gdpB)}{' '}
                  <span style={{ fontSize: 11, color: target.gdpGrowthPct >= 0 ? '#84c294' : '#e07b7b' }}>
                    ({target.gdpGrowthPct >= 0 ? '+' : ''}
                    {target.gdpGrowthPct.toFixed(1)}%)
                  </span>
                </div>
              </div>
              <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.16)', borderRadius: 6, padding: '8px 10px' }}>
                <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Energia</div>
                <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: target.energyReserveRatio < 0.95 ? '#e07b7b' : '#84c294', marginTop: 2 }}>
                  {Math.round(target.energyReserveRatio * 100)}%{' '}
                  <span style={{ fontSize: 11, color: 'var(--text-secondary)' }}>({target.energySupplyGW.toFixed(0)} GW)</span>
                </div>
              </div>
              <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.16)', borderRadius: 6, padding: '8px 10px' }}>
                <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Stabilità / Inflaz.</div>
                <div className="num" style={{ fontSize: 13, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
                  {Math.round(target.stabilityPct)}% · {target.inflationPct.toFixed(1)}%
                </div>
              </div>
              <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.16)', borderRadius: 6, padding: '8px 10px' }}>
                <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Forza Militare</div>
                <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: '#d4bd85', marginTop: 2 }}>
                  {Math.round(target.militaryStrength)} / 100
                </div>
              </div>
            </div>

            {/* Alliances & Active Agreements */}
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
              {target.alliances.map((a) => (
                <span
                  key={a}
                  style={{
                    fontSize: 10.5,
                    fontWeight: 700,
                    padding: '2px 7px',
                    borderRadius: 4,
                    background: 'rgba(125, 156, 181, 0.18)',
                    border: '1px solid rgba(125, 156, 181, 0.32)',
                    color: '#bed2e3',
                  }}
                >
                  {a}
                </span>
              ))}
              {hasTrade && (
                <span style={{ fontSize: 10.5, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(110,168,125,0.18)', color: '#a6cfb0' }}>
                  Accordo Comm.
                </span>
              )}
              {hasEnergy && (
                <span style={{ fontSize: 10.5, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(201,157,80,0.18)', color: '#dec084' }}>
                  Patto Energia
                </span>
              )}
              {isSanctioned && (
                <span style={{ fontSize: 10.5, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(194,93,93,0.2)', color: '#e6a5a5' }}>
                  Sanzionata{activeInstruments.length > 0 ? `: ${activeInstruments.map((item) => SANCTION_LABEL[item]).join(', ')}` : ''}
                </span>
              )}
            </div>

            {/* Quick status summary & jump to Diplomacy */}
            {incomingProposalsFromTarget.length > 0 && onOpenDiplomacySummit && (
              <button
                type="button"
                className="btn btn-amber btn-sm btn-block"
                style={{ justifyContent: 'center' }}
                onClick={() => onOpenDiplomacySummit(target.isoNum)}
              >
                <Inbox size={12} /> Proposta Diplomatica in Arrivo ({incomingProposalsFromTarget.length})
              </button>
            )}

            {bilateralTreaties.length > 0 && (
              <div
                style={{
                  background: 'rgba(13, 17, 21, 0.72)',
                  border: '1px solid rgba(200, 174, 116, 0.22)',
                  borderRadius: 6,
                  padding: '8px 10px',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 6,
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <span style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.04em', color: '#c8ae74' }}>
                    Trattati Attivi ({bilateralTreaties.length})
                  </span>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    style={{ padding: '2px 6px', fontSize: 10.5 }}
                    onClick={() => setCardTab('diplomacy')}
                  >
                    Gestisci →
                  </button>
                </div>
                {bilateralTreaties.map((t) => {
                  const meta = TREATY_CATALOG[t.type];
                  const daysLeft = Math.max(0, t.expiresDay - effectiveDipWorld.day);
                  return (
                    <div
                      key={t.id}
                      style={{
                        borderLeft: '2px solid #6ea87d',
                        paddingLeft: 8,
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 2,
                      }}
                    >
                      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                        <span style={{ fontSize: 11.5, fontWeight: 700, color: '#ece7da' }}>
                          {meta.shortLabel}{' '}
                          <span className="num" style={{ fontSize: 10, color: '#dfd0a6' }}>
                            Liv.{t.level}
                          </span>
                        </span>
                        <span
                          className="num"
                          style={{
                            fontSize: 10.5,
                            fontWeight: 700,
                            color: daysLeft <= 120 ? '#dec084' : '#a6cfb0',
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: 3,
                            flexShrink: 0,
                          }}
                        >
                          <Clock size={10} />
                          {daysLeft}g
                        </span>
                      </div>
                      <div style={{ fontSize: 10.5, color: 'var(--text-secondary)', lineHeight: 1.35 }}>
                        {t.monthlyBonusSummary}
                      </div>
                    </div>
                  );
                })}
              </div>
            )}

            <button
              type="button"
              className="btn btn-secondary btn-sm btn-block"
              style={{ justifyContent: 'center' }}
              onClick={() => setCardTab('diplomacy')}
            >
              <Handshake size={12} color="#c8ae74" /> Apri Azioni Diplomatiche e Vertici →
            </button>
          </>
        )}

        {cardTab === 'diplomacy' && (
          <>
            {/* Trattati & Vertice Bilaterale */}
            {target.occupation !== 'annexed' && (onOpenDiplomacyTreaty || onOpenDiplomacySummit) && (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <span
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: 5,
                      fontSize: 10.5,
                      fontWeight: 700,
                      textTransform: 'uppercase',
                      letterSpacing: '0.05em',
                      color: '#c8ae74',
                    }}
                  >
                    <FileCheck2 size={12} /> Trattati Bilaterali
                  </span>
                  <span className="num" style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>
                    {bilateralTreaties.length} attiv{bilateralTreaties.length === 1 ? 'o' : 'i'}
                  </span>
                </div>

                {bilateralTreaties.length > 0 ? (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                    {bilateralTreaties.map((t) => {
                      const meta = TREATY_CATALOG[t.type];
                      const daysLeft = Math.max(0, t.expiresDay - effectiveDipWorld.day);
                      return (
                        <div
                          key={t.id}
                          style={{
                            background: 'rgba(13, 17, 21, 0.8)',
                            border: '1px solid rgba(200, 174, 116, 0.24)',
                            borderLeft: '2px solid #6ea87d',
                            borderRadius: 5,
                            padding: '6px 9px',
                            display: 'flex',
                            flexDirection: 'column',
                            gap: 3,
                          }}
                          title={`${t.title} — ${t.monthlyBonusSummary}`}
                        >
                          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                            <div style={{ fontSize: 11.5, fontWeight: 700, color: '#ece7da' }}>
                              {meta.shortLabel}{' '}
                              <span className="num" style={{ fontSize: 10, color: '#dfd0a6' }}>
                                Liv.{t.level}
                              </span>
                            </div>
                            <span
                              className="num"
                              style={{
                                fontSize: 10.5,
                                fontWeight: 700,
                                color: daysLeft <= 120 ? '#dec084' : '#a6cfb0',
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: 3,
                                flexShrink: 0,
                              }}
                            >
                              <Clock size={10} />
                              {daysLeft}g
                            </span>
                          </div>
                          <div style={{ fontSize: 10.5, color: 'var(--text-secondary)', lineHeight: 1.38 }}>
                            {t.monthlyBonusSummary}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                ) : (
                  <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                    Nessun trattato bilaterale dettagliato attivo con {target.name}.
                  </div>
                )}

                {incomingProposalsFromTarget.length > 0 && onOpenDiplomacySummit && (
                  <button
                    type="button"
                    className="btn btn-amber btn-sm btn-block"
                    style={{ justifyContent: 'center' }}
                    onClick={() => onOpenDiplomacySummit(target.isoNum)}
                  >
                    <Inbox size={12} /> Proposta Diplomatica in Arrivo ({incomingProposalsFromTarget.length})
                  </button>
                )}

                {onOpenDiplomacyTreaty && (
                  <button
                    type="button"
                    className="btn btn-secondary btn-sm btn-block"
                    style={{ justifyContent: 'center' }}
                    disabled={atWar}
                    onClick={() => onOpenDiplomacyTreaty(target.isoNum)}
                    title={`Apri il negoziatore trattati con ${target.name}`}
                  >
                    <FileCheck2 size={12} color="#c8ae74" /> Negozia Trattato Bilaterale
                  </button>
                )}
              </div>
            )}

            {/* Unified Official Summits (same system, tracks, cooldowns & effects as Mondo -> Vertici & Scambi) */}
            {onHoldSummit && !atWar && target.occupation !== 'annexed' && (
              <div style={{ borderTop: '1px solid rgba(154,165,177,0.16)', paddingTop: 9 }}>
                <div
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    gap: 6,
                    marginBottom: 6,
                  }}
                >
                  <span
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: 5,
                      fontSize: 10.5,
                      fontWeight: 700,
                      textTransform: 'uppercase',
                      letterSpacing: '0.05em',
                      color: '#c8ae74',
                    }}
                  >
                    <Briefcase size={12} /> Vertici tra Funzionari
                  </span>
                  {onOpenDiplomacySummit && (
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      style={{ padding: '1px 5px', fontSize: 10 }}
                      onClick={() => onOpenDiplomacySummit(target.isoNum)}
                    >
                      Storico →
                    </button>
                  )}
                </div>
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 6 }}>
                  {SUMMIT_TRACK_ORDER.map((track) => {
                    const meta = SUMMIT_TRACKS[track];
                    const cdLeft = getSummitCooldownRemaining(effectiveDipWorld, target.isoNum, track);
                    const hostOff = getSummitOfficial(player, track, false);
                    const guestOff = getSummitOfficial(target, track, true);
                    const lackCp = player.politicalCapital < meta.politicalCost;
                    const lackCash = meta.treasuryCostB > 0 && player.treasuryB - meta.treasuryCostB < -30;
                    const disabled = !canGovAct || cdLeft > 0 || !hostOff || !guestOff || lackCp || lackCash;

                    const trackIcon =
                      track === 'heads_of_government' ? (
                        <Users size={12} color="#c8ae74" />
                      ) : track === 'foreign' ? (
                        <Globe2 size={12} color="#8baec7" />
                      ) : track === 'economy' ? (
                        <Landmark size={12} color="#c8ae74" />
                      ) : track === 'energy' ? (
                        <Zap size={12} color="#dec084" />
                      ) : track === 'defense' ? (
                        <Shield size={12} color="#b2a5c4" />
                      ) : (
                        <Eye size={12} color="#74a882" />
                      );

                    return (
                      <button
                        key={track}
                        type="button"
                        className="btn btn-secondary btn-sm"
                        style={{ justifyContent: 'space-between', padding: '5px 8px' }}
                        disabled={disabled}
                        onClick={() => onHoldSummit(target.isoNum, track)}
                        title={`${meta.label} (${meta.politicalCost} CP${meta.treasuryCostB > 0 ? ` · ${formatBillions(meta.treasuryCostB)}` : ''}) — ${meta.effectsPreview}${!hostOff ? ' [Dicastero vacante]' : ''}`}
                      >
                        <span style={{ display: 'inline-flex', alignItems: 'center', gap: 5, minWidth: 0 }}>
                          {trackIcon}
                          <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                            {meta.shortLabel}
                          </span>
                        </span>
                        <span className="num" style={{ fontSize: 9.5, color: cdLeft > 0 ? '#dec084' : '#9ea8b3', flexShrink: 0 }}>
                          {cdLeft > 0 ? `${cdLeft}g` : `${meta.politicalCost}CP`}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            {/* Diplomatic Actions (non-duplicated bilateral relations, aid, sanctions & war) */}
            <div style={{ borderTop: '1px solid rgba(154,165,177,0.16)', paddingTop: 9 }}>
              <div style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.05em', color: 'var(--text-secondary)', marginBottom: 7 }}>
                Relazioni, Sanzioni & Guerra {!canGovAct && '(Solo Governo)'}
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
                <button
                  className="btn btn-secondary btn-sm"
                  disabled={!canGovAct}
                  onClick={() => onDiplomaticAction(target.isoNum, 'improve')}
                >
                  <HeartHandshake size={13} color="#84c294" /> Migliora Relaz.
                </button>
                <button
                  className="btn btn-secondary btn-sm"
                  disabled={!canGovAct}
                  onClick={() => onDiplomaticAction(target.isoNum, 'denounce')}
                >
                  <Flame size={13} color="#d69562" /> Denuncia
                </button>
                <button
                  className="btn btn-secondary btn-sm"
                  disabled={!canGovAct || atWar}
                  onClick={() => onDiplomaticAction(target.isoNum, 'aid')}
                >
                  <Shield size={13} color="#9bc0db" /> Aiuti ($4B)
                </button>
                {openInstruments.map((instrument) => (
                  <button
                    key={instrument}
                    className="btn btn-secondary btn-sm"
                    disabled={!canGovAct}
                    onClick={() => onDiplomaticAction(target.isoNum, 'sanction', [instrument])}
                  >
                    <Ban size={13} color="#e07b7b" /> Sanz. {SANCTION_LABEL[instrument]}
                  </button>
                ))}
                {isSanctioned && (
                  <button
                    className="btn btn-secondary btn-sm"
                    disabled={!canGovAct}
                    onClick={() => onDiplomaticAction(target.isoNum, 'lift_sanction')}
                  >
                    <Ban size={13} color="#84c294" /> Revoca Sanzioni
                  </button>
                )}
                {bothEU && !world.euFederated && (
                  <button
                    className="btn btn-primary btn-sm"
                    style={{ gridColumn: 'span 2', justifyContent: 'center' }}
                    disabled={!canGovAct}
                    onClick={() => onDiplomaticAction(target.isoNum, 'push_eu_federation')}
                  >
                    <Sparkles size={13} /> Vertice Federazione Europea
                  </button>
                )}
                {atWar ? (
                  <button
                    className="btn btn-primary btn-sm"
                    style={{ gridColumn: 'span 2', justifyContent: 'center' }}
                    disabled={!canGovAct || war?.phase === 'capitulated'}
                    onClick={() => onDiplomaticAction(target.isoNum, 'propose_peace')}
                  >
                    {war?.phase === 'capitulated' ? 'Trattato dalla sezione Guerra' : 'Chiedi cessate il fuoco · 10 CP'}
                  </button>
                ) : (
                  <button
                    className="btn btn-danger btn-sm"
                    style={{ gridColumn: 'span 2', justifyContent: 'center' }}
                    disabled={!canGovAct || player.politicalCapital < WAR_DECLARE_COST}
                    onClick={() => onDiplomaticAction(target.isoNum, 'declare_war')}
                  >
                    <Swords size={13} /> Dichiara Guerra · {WAR_DECLARE_COST} CP
                    {player.politicalCapital < WAR_DECLARE_COST ? ` (ne hai ${Math.round(player.politicalCapital)})` : ''}
                  </button>
                )}
              </div>
            </div>
          </>
        )}

        {cardTab === 'intel' && hasIntelTab && playerAgency && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 9 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <span
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 5,
                  fontSize: 10.5,
                  fontWeight: 700,
                  textTransform: 'uppercase',
                  letterSpacing: '0.05em',
                  color: '#c8ae74',
                }}
              >
                <Eye size={12} /> Intelligence & Dossier
              </span>
              <span className="num" style={{ fontSize: 11, color: 'var(--text-secondary)' }}>
                {playerAgency.acronym} · {Math.floor(playerAgency.intelPoints)} IP
              </span>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 7 }}>
              <div
                style={{
                  background: 'rgba(13, 17, 21, 0.78)',
                  border: '1px solid rgba(154, 165, 177, 0.16)',
                  borderRadius: 6,
                  padding: '7px 9px',
                }}
              >
                <div style={{ fontSize: 10, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
                  Livello Dossier
                </div>
                <div className="num" style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
                  {DOSSIER_TIER_LABELS_IT[targetDossier?.tier ?? 'none']} ·{' '}
                  {Math.round(targetDossier?.intelLevel ?? 0)}/100
                </div>
              </div>
              <div
                style={{
                  background: 'rgba(13, 17, 21, 0.78)',
                  border: targetNetwork?.compromised
                    ? '1px solid rgba(194, 93, 93, 0.48)'
                    : '1px solid rgba(154, 165, 177, 0.16)',
                  borderRadius: 6,
                  padding: '7px 9px',
                }}
              >
                <div style={{ fontSize: 10, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
                  Rete Clandestina
                </div>
                <div
                  className="num"
                  style={{
                    fontSize: 12.5,
                    fontWeight: 700,
                    marginTop: 2,
                    color: targetNetwork?.compromised
                      ? '#e6a5a5'
                      : targetNetwork
                        ? '#a6cfb0'
                        : 'var(--text-secondary)',
                  }}
                >
                  {targetNetwork
                    ? `${Math.round(targetNetwork.infiltration)}%${
                        targetNetwork.compromised ? ' (Esposta)' : ''
                      }`
                    : 'Assente'}
                </div>
              </div>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
              {onLaunchCovertOp && (
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  disabled={!infiltratePreview?.canLaunch}
                  onClick={() => onLaunchCovertOp(target.isoNum, 'infiltrate_network')}
                  title={
                    infiltratePreview?.reason ??
                    `Infiltra Rete (10 IP, $0.2B, 2 CP · ${Math.round(
                      infiltratePreview?.successPct ?? 82
                    )}% successo)`
                  }
                >
                  <Network size={12} color="#8baec7" /> Infiltra Rete
                </button>
              )}
              {onLaunchCovertOp && (
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  disabled={!extractPreview?.canLaunch}
                  onClick={() => onLaunchCovertOp(target.isoNum, 'extract_dossier')}
                  title={
                    extractPreview?.reason ??
                    `Raccolta Dossier (12 IP, $0.2B, 2 CP · ${Math.round(
                      extractPreview?.successPct ?? 78
                    )}% successo)`
                  }
                >
                  <FileSearch size={12} color="#c8ae74" /> Raccogli Dossier
                </button>
              )}
              {onOpenIntelligence && (
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  style={{ gridColumn: 'span 2', justifyContent: 'center' }}
                  onClick={() => onOpenIntelligence(target.isoNum)}
                >
                  <Eye size={12} color="#c8ae74" /> Apri Sala Intelligence su {target.name}
                </button>
              )}
            </div>
          </div>
        )}
      </div>
    </aside>
  );
};

export const ForeignNationCard = React.memo(ForeignNationCardInner);
ForeignNationCard.displayName = 'ForeignNationCard';
