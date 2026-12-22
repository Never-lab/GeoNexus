import React, { useMemo } from 'react';
import {
  CampaignDirective,
  Nation,
  ReinforcementPriority,
  TreatyTerm,
  WarRecord,
  WorldState,
} from '../engine/types';
import {
  DIRECTIVE_LABEL,
  frontBrief,
  fuelReadiness,
  landMobility,
  playerFrontProgress,
  PRIORITY_LABEL,
  WAR_DECLARE_COST,
} from '../engine/war';
import { FlagBadge } from './FlagBadge';

interface WarPanelProps {
  world: WorldState;
  player: Nation;
  onDirective: (warId: string, directive: CampaignDirective) => void;
  onPriority: (warId: string, priority: ReinforcementPriority) => void;
  onTreaty: (warId: string, term: TreatyTerm) => void;
  onInspectNation: (isoNum: string) => void;
}

const TERMS: Array<{ id: TreatyTerm; label: string }> = [
  { id: 'status_quo', label: 'Status quo' },
  { id: 'reparations', label: 'Riparazioni' },
  { id: 'occupation', label: 'Occupazione' },
  { id: 'annexation', label: 'Annessione' },
];

const DIRECTIVES: CampaignDirective[] = ['hold', 'limited', 'offensive'];
const PRIORITIES: ReinforcementPriority[] = ['auto', 'high', 'medium', 'low'];

function frontLabel(progress: number): string {
  if (progress >= 55) return 'Stai avanzando';
  if (progress <= -55) return 'Il fronte arretra';
  if (progress > 3) return 'Leggero vantaggio';
  if (progress < -3) return 'Leggero svantaggio';
  return 'Fronte fermo';
}

const WarPanelInner: React.FC<WarPanelProps> = ({
  world,
  player,
  onDirective,
  onPriority,
  onTreaty,
  onInspectNation,
}) => {
  const canGovAct = world.playerRole === 'government';
  const myWars = useMemo(
    () =>
      world.activeWars.filter(
        (war) => war.attackerIso === player.isoNum || war.defenderIso === player.isoNum
      ),
    [world.activeWars, player.isoNum]
  );
  const forces = player.forces;
  const mobility = Math.round(landMobility(player.infrastructureQuality) * 100);
  const fuel = Math.round(fuelReadiness(player) * 100);
  const held = useMemo(
    () =>
      Object.values(world.nations).filter(
        (nation) => nation.controllerIso === player.isoNum && nation.isoNum !== player.isoNum
      ),
    [world.nations, player.isoNum]
  );

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '9px 11px' }}>
        <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>Comando</div>
        <div style={{ fontSize: 11.5, color: '#cbd5e1', marginTop: 4, lineHeight: 1.45 }}>
          Non muovi le unità una per una. Scegli la direttiva e la priorità: lo stato maggiore schiera terra, aria e mare.
          Dichiarare guerra costa {WAR_DECLARE_COST} di Capitale Politico. Ora ne hai {Math.round(player.politicalCapital)}.
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 6, marginTop: 8 }}>
          <Stat label="Terra" value={forces ? Math.round(forces.land) : '—'} />
          <Stat label="Aria" value={forces ? Math.round(forces.air) : '—'} />
          <Stat label="Mare" value={forces ? Math.round(forces.sea) : '—'} />
        </div>
        <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 7, lineHeight: 1.4 }}>
          Infrastrutture {Math.round(player.infrastructureQuality)}: terra al {mobility}%.
          Energia e petrolio: aria e mare al {fuel}%.
        </div>
      </div>

      <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '9px 11px' }}>
        <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
          Conflitti attivi ({world.activeWars.length})
        </div>
        {world.activeWars.length === 0 && (
          <div style={{ fontSize: 12, color: '#9ea8b3', marginTop: 6, lineHeight: 1.45 }}>
            Nessun fronte aperto. Dalla scheda di una nazione puoi dichiarare guerra.
          </div>
        )}
        {world.activeWars.map((war) => {
          const att = world.nations[war.attackerIso];
          const def = world.nations[war.defenderIso];
          if (!att || !def) return null;
          const mine = war.attackerIso === player.isoNum || war.defenderIso === player.isoNum;
          const shown = mine ? playerFrontProgress(war, player.isoNum) : war.attackerProgress;
          return (
            <button
              key={war.id}
              type="button"
              onClick={() => onInspectNation(mine ? (war.attackerIso === player.isoNum ? war.defenderIso : war.attackerIso) : war.defenderIso)}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                width: '100%',
                gap: 8,
                marginTop: 6,
                padding: '4px 0',
                textAlign: 'left',
                cursor: 'pointer',
                color: mine ? '#fecdd3' : '#cbd5e1',
                fontSize: 11.5,
              }}
            >
              <span>
                {att.name} vs {def.name}
                {mine ? ' · tuo' : ''}
              </span>
              <span className="num">
                {shown > 0 ? '+' : ''}
                {Math.round(shown)}
              </span>
            </button>
          );
        })}
      </div>

      {myWars.map((war) => (
        <WarCard
          key={war.id}
          war={war}
          world={world}
          player={player}
          canGovAct={canGovAct}
          onDirective={onDirective}
          onPriority={onPriority}
          onTreaty={onTreaty}
          onInspectNation={onInspectNation}
        />
      ))}

      {held.length > 0 && (
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '9px 11px' }}>
          <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>Territori</div>
          {held.map((nation) => (
            <button
              key={nation.isoNum}
              type="button"
              onClick={() => onInspectNation(nation.isoNum)}
              style={{ display: 'block', marginTop: 6, fontSize: 11.5, color: '#cbd5e1', cursor: 'pointer', textAlign: 'left' }}
            >
              {nation.name} · {nation.occupation === 'annexed' ? 'annesso' : 'occupato'}
            </button>
          ))}
        </div>
      )}
    </div>
  );
};

export const WarPanel = React.memo(WarPanelInner);

const Stat = React.memo(function Stat({ label, value }: { label: string; value: string | number }) {
  return (
    <div style={{ background: 'rgba(5, 9, 20, 0.45)', borderRadius: 7, padding: '6px 8px' }}>
      <div style={{ fontSize: 10, color: '#94a3b8' }}>{label}</div>
      <div className="num" style={{ fontSize: 15, fontWeight: 700, color: '#e0dcd0' }}>{value}</div>
    </div>
  );
});

const Meter = React.memo(function Meter({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 10.5, color: '#cbd5e1' }}>
        <span>{label}</span>
        <span className="num">{value}</span>
      </div>
      <div style={{ height: 5, borderRadius: 99, background: 'rgba(15, 23, 42, 0.7)', marginTop: 3, overflow: 'hidden' }}>
        <div style={{ width: `${Math.max(2, Math.min(100, value))}%`, height: '100%', background: value >= 50 ? '#6ea87d' : '#c25d5d' }} />
      </div>
    </div>
  );
});

const WarCard = React.memo(function WarCard({
  war,
  world,
  player,
  canGovAct,
  onDirective,
  onPriority,
  onTreaty,
  onInspectNation,
}: {
  war: WarRecord;
  world: WorldState;
  player: Nation;
  canGovAct: boolean;
  onDirective: WarPanelProps['onDirective'];
  onPriority: WarPanelProps['onPriority'];
  onTreaty: WarPanelProps['onTreaty'];
  onInspectNation: (isoNum: string) => void;
}) {
  const enemyIso = war.attackerIso === player.isoNum ? war.defenderIso : war.attackerIso;
  const enemy = world.nations[enemyIso];
  const progress = playerFrontProgress(war, player.isoNum);
  const commit = war.attackerIso === player.isoNum ? war.attackerCommit : war.defenderCommit;
  const directive = (war.attackerIso === player.isoNum ? war.attackerDirective : war.defenderDirective) ?? 'limited';
  const priority = (war.attackerIso === player.isoNum ? war.attackerPriority : war.defenderPriority) ?? 'auto';
  const days = Math.max(0, world.day - war.startDay);
  const capitulated = war.phase === 'capitulated';
  const playerWon = capitulated && war.winnerIso === player.isoNum;
  const brief = useMemo(
    () => (enemy ? frontBrief(world, war, player.isoNum) : null),
    [enemy, world, war, player.isoNum]
  );

  if (!enemy || !commit || !brief) return null;

  return (
    <div style={{ background: 'rgba(244, 63, 94, 0.08)', border: '1px solid rgba(244, 63, 94, 0.32)', borderRadius: 10, padding: '10px 11px' }}>
      <button
        type="button"
        onClick={() => onInspectNation(enemy.isoNum)}
        style={{ display: 'flex', alignItems: 'center', gap: 8, width: '100%', textAlign: 'left', cursor: 'pointer' }}
      >
        <FlagBadge iso2={enemy.iso2} size={18} />
        <div>
          <div style={{ fontSize: 13, fontWeight: 700, color: '#fecdd3' }}>{enemy.name}</div>
          <div style={{ fontSize: 10.5, color: '#fda4af' }}>
            {war.attackerIso === player.isoNum ? 'Sei l’attaccante' : 'Sei il difensore'} · {days} {days === 1 ? 'giorno' : 'giorni'}
          </div>
        </div>
      </button>

      <div style={{ marginTop: 8 }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5, color: '#fecdd3' }}>
          <span>{capitulated ? 'Capitolazione' : frontLabel(progress)}</span>
          <span className="num">{progress > 0 ? '+' : ''}{Math.round(progress)}</span>
        </div>
        <div style={{ height: 7, borderRadius: 99, background: 'rgba(15, 23, 42, 0.7)', marginTop: 5, overflow: 'hidden' }}>
          <div
            style={{
              width: `${Math.max(2, Math.min(100, (progress + 100) / 2))}%`,
              height: '100%',
              background: progress >= 0 ? '#6ea87d' : '#c25d5d',
            }}
          />
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 7, marginTop: 8 }}>
        <Meter label="Controllo" value={brief.control} />
        <Meter label="Aria" value={brief.air} />
        <Meter label="Mare" value={brief.sea} />
        <Meter label="Rifornimento" value={brief.supply} />
      </div>

      <div style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 7, lineHeight: 1.4 }}>
        Potenza {brief.ownPower} contro {brief.enemyPower}. Logoramento tuo {Math.round(player.warExhaustion)}% · loro {Math.round(enemy.warExhaustion)}%.
      </div>
      <ul style={{ margin: '6px 0 0', paddingLeft: 16, color: '#cbd5e1', fontSize: 11, lineHeight: 1.4 }}>
        {brief.causes.map((cause) => (
          <li key={cause}>{cause}</li>
        ))}
      </ul>

      {!capitulated && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 7, marginTop: 8 }}>
          <div style={{ fontSize: 11, color: '#e0dcd0' }}>Direttiva</div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
            {DIRECTIVES.map((item) => (
              <button
                key={item}
                type="button"
                className={item === directive ? 'btn btn-primary' : 'btn btn-ghost'}
                style={{ fontSize: 11, padding: '4px 8px' }}
                disabled={!canGovAct}
                onClick={() => onDirective(war.id, item)}
              >
                {DIRECTIVE_LABEL[item]}
              </button>
            ))}
          </div>
          <div style={{ fontSize: 11, color: '#e0dcd0' }}>Priorità rinforzi</div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
            {PRIORITIES.map((item) => (
              <button
                key={item}
                type="button"
                className={item === priority ? 'btn btn-primary' : 'btn btn-ghost'}
                style={{ fontSize: 11, padding: '4px 8px' }}
                disabled={!canGovAct}
                onClick={() => onPriority(war.id, item)}
              >
                {PRIORITY_LABEL[item]}
              </button>
            ))}
          </div>
          <div style={{ fontSize: 10.5, color: '#9ea8b3' }}>
            Schierati: terra {commit.land}, aria {commit.air}, mare {commit.sea}.
          </div>
        </div>
      )}

      {playerWon && (
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5, marginTop: 8 }}>
          {TERMS.map((term) => (
            <button
              key={term.id}
              className="btn btn-primary"
              style={{ fontSize: 11, padding: '4px 8px' }}
              disabled={!canGovAct}
              onClick={() => onTreaty(war.id, term.id)}
            >
              {term.label}
            </button>
          ))}
        </div>
      )}

      {capitulated && !playerWon && (
        <div style={{ fontSize: 11.5, color: '#fda4af', marginTop: 8 }}>
          Hai capitolato. Il vincitore impone l’occupazione.
        </div>
      )}
    </div>
  );
});
