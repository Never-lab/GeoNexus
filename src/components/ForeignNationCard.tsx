import React from 'react';
import {
  Ban,
  Briefcase,
  Flame,
  Globe2,
  Handshake,
  HeartHandshake,
  Landmark,
  Shield,
  Sparkles,
  Swords,
  X,
  Zap,
} from 'lucide-react';
import { Nation, SanctionInstrument, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { BLOC_LABEL, instrumentsFrom, SANCTION_INSTRUMENTS } from '../engine/systems';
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
}

export const ForeignNationCard: React.FC<ForeignNationCardProps> = ({
  world,
  player,
  target,
  onClose,
  onDiplomaticAction,
  onMinisterialMission,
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
  const foreignLeader = getHeadOfGovernment(target);
  const foreignCab = getCabinetMap(target);
  const keyCounterparts = [
    { label: 'Esteri', pol: foreignCab.foreign },
    { label: 'Economia', pol: foreignCab.economy },
    { label: 'Difesa', pol: foreignCab.defense },
  ].filter((x) => Boolean(x.pol));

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
        background: 'rgba(20, 25, 31, 0.94)',
        backdropFilter: 'blur(12px)',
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
