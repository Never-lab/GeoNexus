import React, { useMemo } from 'react';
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
import { CovertOpType, Nation, SanctionInstrument, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { BLOC_LABEL, instrumentsFrom, SANCTION_INSTRUMENTS } from '../engine/systems';
import {
  DOSSIER_TIER_LABELS_IT,
  computeCovertOpPreview,
  ensureWorldIntelligence,
} from '../engine/intelligence';
import {
  TREATY_CATALOG,
  ensureWorldDiplomacy,
  getIncomingProposals,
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
  onMinisterialMission,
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

  return (
    <div
      className="foreign-inspector-card"
      style={{
        position: 'fixed',
        top: 66,
        right: 16,
        width: 340,
        maxHeight: 'calc(100vh - 150px)',
        overflowY: 'auto',
        background: 'var(--bg-panel, rgba(18, 23, 29, 0.96))',
        border: atWar
          ? '1px solid rgba(194, 93, 93, 0.62)'
          : '1px solid rgba(200, 174, 116, 0.42)',
        borderRadius: 9,
        padding: 14,
        zIndex: 35,
        boxShadow: '0 14px 36px rgba(0, 0, 0, 0.58)',
      }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
          <FlagBadge iso2={target.iso2} size={24} />
          <div>
            <div style={{ fontSize: 16, fontWeight: 700, color: '#ece7da' }}>{target.name}</div>
            <div style={{ fontSize: 11, color: '#9ea8b3' }}>
              {target.capital} · {target.governmentType}
              {target.bloc ? ` · ${BLOC_LABEL[target.bloc]}` : ''}
              {holder ? ` · ${target.occupation === 'annexed' ? 'Territorio di' : 'Occupato da'} ${holder.name}` : ''}
            </div>
          </div>
        </div>
        <button className="btn btn-ghost" style={{ padding: 4 }} onClick={onClose}>
          <X size={15} />
        </button>
      </div>

      {/* Foreign Leadership & Key Counterparts Dossier */}
      {foreignLeader && (
        <div
          style={{
            marginTop: 10,
            padding: '8px 10px',
            borderRadius: 6,
            background: 'rgba(13, 17, 21, 0.72)',
            border: '1px solid rgba(200, 174, 116, 0.24)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
            <PoliticianPortrait politician={foreignLeader} iso2={target.iso2} size={46} />
            <div style={{ minWidth: 0, flex: 1 }}>
              <div style={{ fontSize: 9.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#c8ae74' }}>
                {foreignLeader.roleTitle}
              </div>
              <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {foreignLeader.firstName} {foreignLeader.lastName}
              </div>
              <div style={{ fontSize: 10.5, color: '#9ea8b3', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {foreignLeader.ideologyLabel} · {foreignLeader.age} anni
              </div>
            </div>
          </div>

          {keyCounterparts.length > 0 && (
            <div style={{ display: 'flex', gap: 6, marginTop: 8, paddingTop: 7, borderTop: '1px solid rgba(154,165,177,0.12)' }}>
              {keyCounterparts.map(({ label, pol }) =>
                pol ? (
                  <div
                    key={label}
                    style={{
                      flex: 1,
                      minWidth: 0,
                      display: 'flex',
                      alignItems: 'center',
                      gap: 5,
                      background: 'rgba(24, 29, 36, 0.72)',
                      padding: '4px 5px',
                      borderRadius: 4,
                    }}
                    title={`${pol.roleTitle}: ${pol.firstName} ${pol.lastName} (Comp. ${pol.competence})`}
                  >
                    <PoliticianPortrait politician={pol} size={22} rounded={3} />
                    <div style={{ minWidth: 0 }}>
                      <div style={{ fontSize: 8.5, color: '#8b96a3', textTransform: 'uppercase' }}>{label}</div>
                      <div style={{ fontSize: 10, fontWeight: 600, color: '#dde1e6', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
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

      {/* Relations Bar */}
      <div style={{ marginTop: 10, padding: '8px 10px', borderRadius: 6, background: 'rgba(13, 17, 21, 0.72)', border: '1px solid rgba(154, 165, 177, 0.14)' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5 }}>
          <span style={{ color: '#9ea8b3' }}>Relazioni con {player.name}</span>
          <span
            className="num"
            style={{
              fontWeight: 700,
              color: atWar ? '#c25d5d' : rel >= 35 ? '#6ea87d' : rel >= -10 ? '#c8ced4' : '#c97272',
            }}
          >
            {atWar ? `IN GUERRA · fronte ${front > 0 ? '+' : ''}${Math.round(front)}` : `${rel >= 0 ? '+' : ''}${rel} / 100`}
          </span>
        </div>
        <div style={{ height: 5, borderRadius: 2, background: 'rgba(154,165,177,0.18)', marginTop: 5, overflow: 'hidden' }}>
          <div
            style={{
              width: `${Math.max(2, Math.min(100, (rel + 100) / 2))}%`,
              height: '100%',
              background: atWar ? '#b84b4b' : rel >= 30 ? '#6ea87d' : rel >= -15 ? '#7d9cb5' : '#b8764c',
            }}
          />
        </div>
      </div>

      {/* Core Foreign Telemetry */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 7, marginTop: 10 }}>
        <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.14)', borderRadius: 6, padding: '7px 9px' }}>
          <div style={{ fontSize: 10, color: '#9ea8b3' }}>PIL & Crescita</div>
          <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
            {formatBillions(target.gdpB)}{' '}
            <span style={{ fontSize: 11, color: target.gdpGrowthPct >= 0 ? '#6ea87d' : '#c25d5d' }}>
              ({target.gdpGrowthPct >= 0 ? '+' : ''}
              {target.gdpGrowthPct.toFixed(1)}%)
            </span>
          </div>
        </div>
        <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.14)', borderRadius: 6, padding: '7px 9px' }}>
          <div style={{ fontSize: 10, color: '#9ea8b3' }}>Energia</div>
          <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: target.energyReserveRatio < 0.95 ? '#c25d5d' : '#74a882' }}>
            {Math.round(target.energyReserveRatio * 100)}%{' '}
            <span style={{ fontSize: 10.5, color: '#9ea8b3' }}>({target.energySupplyGW.toFixed(0)} GW)</span>
          </div>
        </div>
        <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.14)', borderRadius: 6, padding: '7px 9px' }}>
          <div style={{ fontSize: 10, color: '#9ea8b3' }}>Stabilità / Inflaz.</div>
          <div className="num" style={{ fontSize: 13, fontWeight: 700, color: '#e0dcd0' }}>
            {Math.round(target.stabilityPct)}% · {target.inflationPct.toFixed(1)}%
          </div>
        </div>
        <div style={{ background: 'rgba(27, 33, 41, 0.85)', border: '1px solid rgba(154, 165, 177, 0.14)', borderRadius: 6, padding: '7px 9px' }}>
          <div style={{ fontSize: 10, color: '#9ea8b3' }}>Forza Militare</div>
          <div className="num" style={{ fontSize: 13.5, fontWeight: 700, color: '#c8ae74' }}>
            {Math.round(target.militaryStrength)} / 100
          </div>
        </div>
      </div>

      {/* Alliances & Active Treaties */}
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5, marginTop: 9 }}>
        {target.alliances.map((a) => (
          <span
            key={a}
            style={{
              fontSize: 10,
              fontWeight: 700,
              padding: '2px 7px',
              borderRadius: 4,
              background: 'rgba(125, 156, 181, 0.16)',
              color: '#b0c6d8',
            }}
          >
            {a}
          </span>
        ))}
        {hasTrade && (
          <span style={{ fontSize: 10, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(110,168,125,0.18)', color: '#a6cfb0' }}>
            Accordo Comm.
          </span>
        )}
        {hasEnergy && (
          <span style={{ fontSize: 10, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(201,157,80,0.18)', color: '#dec084' }}>
            Patto Energia
          </span>
        )}
        {isSanctioned && (
          <span style={{ fontSize: 10, fontWeight: 700, padding: '2px 7px', borderRadius: 4, background: 'rgba(194,93,93,0.2)', color: '#dfa0a0' }}>
            Sanzionata{activeInstruments.length > 0 ? `: ${activeInstruments.map((item) => SANCTION_LABEL[item]).join(', ')}` : ''}
          </span>
        )}
      </div>

      {/* Modulo 4: Trattati & Vertice Bilaterale */}
      {target.occupation !== 'annexed' && (onOpenDiplomacyTreaty || onOpenDiplomacySummit) && (
        <div style={{ marginTop: 11, borderTop: '1px solid rgba(154,165,177,0.16)', paddingTop: 9 }}>
          <div
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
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
              <FileCheck2 size={12} /> Trattati & Vertice Bilaterale
            </span>
            <span className="num" style={{ fontSize: 10, color: '#9ea8b3' }}>
              {bilateralTreaties.length} attiv{bilateralTreaties.length === 1 ? 'o' : 'i'}
            </span>
          </div>

          {bilateralTreaties.length > 0 ? (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 5, marginBottom: 7 }}>
              {bilateralTreaties.map((t) => {
                const meta = TREATY_CATALOG[t.type];
                const daysLeft = Math.max(0, t.expiresDay - effectiveDipWorld.day);
                return (
                  <div
                    key={t.id}
                    style={{
                      background: 'rgba(13, 17, 21, 0.78)',
                      border: '1px solid rgba(200, 174, 116, 0.24)',
                      borderLeft: '2px solid #6ea87d',
                      borderRadius: 5,
                      padding: '5px 8px',
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      gap: 6,
                    }}
                    title={`${t.title} — ${t.monthlyBonusSummary}`}
                  >
                    <div style={{ minWidth: 0 }}>
                      <div
                        style={{
                          fontSize: 11,
                          fontWeight: 700,
                          color: '#ece7da',
                          whiteSpace: 'nowrap',
                          overflow: 'hidden',
                          textOverflow: 'ellipsis',
                        }}
                      >
                        {meta.shortLabel}{' '}
                        <span className="num" style={{ fontSize: 9.5, color: '#dfd0a6' }}>
                          Liv.{t.level}
                        </span>
                      </div>
                      <div
                        style={{
                          fontSize: 9.5,
                          color: '#9ea8b3',
                          whiteSpace: 'nowrap',
                          overflow: 'hidden',
                          textOverflow: 'ellipsis',
                        }}
                      >
                        {t.monthlyBonusSummary}
                      </div>
                    </div>
                    <span
                      className="num"
                      style={{
                        fontSize: 10,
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
                );
              })}
            </div>
          ) : (
            <div style={{ fontSize: 10.5, color: '#8b96a3', marginBottom: 7 }}>
              Nessun trattato bilaterale dettagliato attivo con {target.name}.
            </div>
          )}

          {incomingProposalsFromTarget.length > 0 && onOpenDiplomacySummit && (
            <button
              type="button"
              className="btn btn-amber btn-sm btn-block"
              style={{ marginBottom: 6, justifyContent: 'center' }}
              onClick={() => onOpenDiplomacySummit(target.isoNum)}
            >
              <Inbox size={12} /> Proposta Diplomatica in Arrivo ({incomingProposalsFromTarget.length})
            </button>
          )}

          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 5 }}>
            {onOpenDiplomacyTreaty && (
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                disabled={atWar}
                onClick={() => onOpenDiplomacyTreaty(target.isoNum)}
                title={`Apri il negoziatore trattati con ${target.name}`}
              >
                <FileCheck2 size={12} color="#c8ae74" /> Negozia Trattato
              </button>
            )}
            {onOpenDiplomacySummit && (
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                disabled={atWar}
                onClick={() => onOpenDiplomacySummit(target.isoNum)}
                title={`Convoca un vertice bilaterale tra funzionari con ${target.name}`}
              >
                <Users size={12} color="#7d9cb5" /> Vertice Funzionari
              </button>
            )}
          </div>
        </div>
      )}

      {/* Bilateral Ministerial Missions */}
      {onMinisterialMission && !atWar && (
        <div style={{ marginTop: 11, borderTop: '1px solid rgba(154,165,177,0.16)', paddingTop: 9 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.05em', color: '#c8ae74', marginBottom: 6 }}>
            <Briefcase size={12} /> Missioni Bilaterali tra Ministri
          </div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 5 }}>
            <button
              className="btn btn-secondary btn-sm"
              disabled={!canGovAct}
              onClick={() => onMinisterialMission(target.isoNum, 'foreign')}
              title="Invia il tuo Ministro degli Esteri a incontrare il collega"
            >
              <Globe2 size={12} color="#7d9cb5" /> Vertice Esteri
            </button>
            <button
              className="btn btn-secondary btn-sm"
              disabled={!canGovAct}
              onClick={() => onMinisterialMission(target.isoNum, 'economy')}
              title="Invia il Ministro dell'Economia per intese industriali e commerciali"
            >
              <Landmark size={12} color="#c8ae74" /> Vertice Economia
            </button>
            <button
              className="btn btn-secondary btn-sm"
              disabled={!canGovAct}
              onClick={() => onMinisterialMission(target.isoNum, 'energy')}
              title="Invia il Ministro dell'Energia per corridoi gas/elettricità"
            >
              <Zap size={12} color="#c99d50" /> Vertice Energia
            </button>
            <button
              className="btn btn-secondary btn-sm"
              disabled={!canGovAct}
              onClick={() => onMinisterialMission(target.isoNum, 'defense')}
              title="Invia il Ministro della Difesa per cooperazione militare"
            >
              <Shield size={12} color="#9588a8" /> Vertice Difesa
            </button>
          </div>
        </div>
      )}

      {/* Intelligence & Dossier Summary (Major Power Government Only) */}
      {showIntelSection && playerAgency && (
        <div
          style={{
            marginTop: 11,
            borderTop: '1px solid rgba(154,165,177,0.16)',
            paddingTop: 9,
          }}
        >
          <div
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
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
              <Eye size={12} /> Intelligence & Dossier
            </span>
            <span className="num" style={{ fontSize: 10.5, color: '#9ea8b3' }}>
              {playerAgency.acronym} · {Math.floor(playerAgency.intelPoints)} IP
            </span>
          </div>

          <div
            style={{
              display: 'grid',
              gridTemplateColumns: '1fr 1fr',
              gap: 6,
              marginBottom: 7,
            }}
          >
            <div
              style={{
                background: 'rgba(13, 17, 21, 0.78)',
                border: '1px solid rgba(154, 165, 177, 0.14)',
                borderRadius: 5,
                padding: '5px 8px',
              }}
            >
              <div style={{ fontSize: 9.5, color: '#9ea8b3', textTransform: 'uppercase' }}>
                Livello Dossier
              </div>
              <div className="num" style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
                {DOSSIER_TIER_LABELS_IT[targetDossier?.tier ?? 'none']} ·{' '}
                {Math.round(targetDossier?.intelLevel ?? 0)}/100
              </div>
            </div>
            <div
              style={{
                background: 'rgba(13, 17, 21, 0.78)',
                border: targetNetwork?.compromised
                  ? '1px solid rgba(194, 93, 93, 0.45)'
                  : '1px solid rgba(154, 165, 177, 0.14)',
                borderRadius: 5,
                padding: '5px 8px',
              }}
            >
              <div style={{ fontSize: 9.5, color: '#9ea8b3', textTransform: 'uppercase' }}>
                Rete Clandestina
              </div>
              <div
                className="num"
                style={{
                  fontSize: 12,
                  fontWeight: 700,
                  color: targetNetwork?.compromised
                    ? '#dfa0a0'
                    : targetNetwork
                      ? '#a6cfb0'
                      : '#9ea8b3',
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

          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 5 }}>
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
                <Network size={12} color="#7d9cb5" /> Infiltra Rete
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
                className="btn btn-ghost btn-sm"
                style={{ gridColumn: 'span 2', justifyContent: 'center' }}
                onClick={() => onOpenIntelligence(target.isoNum)}
              >
                <Eye size={12} color="#c8ae74" /> Apri Sala Intelligence su {target.name}
              </button>
            )}
          </div>
        </div>
      )}

      {/* Diplomatic Actions */}
      <div style={{ marginTop: 12, borderTop: '1px solid rgba(154,165,177,0.16)', paddingTop: 10 }}>
        <div style={{ fontSize: 11, fontWeight: 700, textTransform: 'uppercase', color: '#9ea8b3', marginBottom: 7 }}>
          Azioni Diplomatiche {!canGovAct && '(Solo Governo)'}
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
          <button
            className="btn btn-ghost"
            disabled={!canGovAct}
            onClick={() => onDiplomaticAction(target.isoNum, 'improve')}
          >
            <HeartHandshake size={13} color="#74a882" /> Migliora Relaz.
          </button>
          <button
            className="btn btn-ghost"
            disabled={!canGovAct}
            onClick={() => onDiplomaticAction(target.isoNum, 'denounce')}
          >
            <Flame size={13} color="#c98856" /> Denuncia
          </button>
          {!hasTrade && !atWar && (
            <button
              className="btn btn-ghost"
              disabled={!canGovAct}
              onClick={() => onDiplomaticAction(target.isoNum, 'trade_deal')}
            >
              <Handshake size={13} color="#8ba8be" /> Accordo Comm.
            </button>
          )}
          {!hasEnergy && !atWar && (
            <button
              className="btn btn-ghost"
              disabled={!canGovAct}
              onClick={() => onDiplomaticAction(target.isoNum, 'energy_deal')}
            >
              <Zap size={13} color="#c99d50" /> Patto Energia
            </button>
          )}
          <button
            className="btn btn-ghost"
            disabled={!canGovAct || atWar}
            onClick={() => onDiplomaticAction(target.isoNum, 'aid')}
          >
            <Shield size={13} color="#8ba8be" /> Aiuti ($4B)
          </button>
          {openInstruments.map((instrument) => (
            <button
              key={instrument}
              className="btn btn-ghost"
              disabled={!canGovAct}
              onClick={() => onDiplomaticAction(target.isoNum, 'sanction', [instrument])}
            >
              <Ban size={13} color="#c25d5d" /> Sanz. {SANCTION_LABEL[instrument]}
            </button>
          ))}
          {isSanctioned && (
            <button
              className="btn btn-ghost"
              disabled={!canGovAct}
              onClick={() => onDiplomaticAction(target.isoNum, 'lift_sanction')}
            >
              <Ban size={13} color="#74a882" /> Revoca Sanzioni
            </button>
          )}
          {bothEU && !world.euFederated && (
            <button
              className="btn btn-primary"
              style={{ gridColumn: 'span 2', justifyContent: 'center' }}
              disabled={!canGovAct}
              onClick={() => onDiplomaticAction(target.isoNum, 'push_eu_federation')}
            >
              <Sparkles size={13} /> Vertice Federazione Europea
            </button>
          )}
          {atWar ? (
            <button
              className="btn btn-primary"
              style={{ gridColumn: 'span 2', justifyContent: 'center' }}
              disabled={!canGovAct || war?.phase === 'capitulated'}
              onClick={() => onDiplomaticAction(target.isoNum, 'propose_peace')}
            >
              {war?.phase === 'capitulated' ? 'Trattato dalla sezione Guerra' : 'Chiedi cessate il fuoco · 10 CP'}
            </button>
          ) : (
            <button
              className="btn btn-danger"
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
    </div>
  );
};

export const ForeignNationCard = React.memo(ForeignNationCardInner);
ForeignNationCard.displayName = 'ForeignNationCard';
