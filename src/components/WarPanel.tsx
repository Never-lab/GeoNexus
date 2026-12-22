import React from 'react';
import { Nation, TreatyTerm, WarRecord, WorldState } from '../engine/types';
import {
  fuelReadiness,
  landMobility,
  playerFrontProgress,
  WAR_DECLARE_COST,
} from '../engine/war';
import { FlagBadge } from './FlagBadge';

interface WarPanelProps {
  world: WorldState;
  player: Nation;
  onCommit: (warId: string, commit: { land: number; air: number; sea: number }) => void;
  onTreaty: (warId: string, term: TreatyTerm) => void;
  onInspectNation: (isoNum: string) => void;
}

const TERMS: Array<{ id: TreatyTerm; label: string }> = [
  { id: 'status_quo', label: 'Status quo' },
  { id: 'reparations', label: 'Riparazioni' },
  { id: 'occupation', label: 'Occupazione' },
  { id: 'annexation', label: 'Annessione' },
];

function frontLabel(progress: number): string {
  if (progress >= 55) return 'Stai avanzando';
  if (progress <= -55) return 'Il fronte arretra';
  if (progress > 8) return 'Leggero vantaggio';
  if (progress < -8) return 'Leggero svantaggio';
  return 'Fronte fermo';
}

export const WarPanel: React.FC<WarPanelProps> = ({
  world,
  player,
  onCommit,
  onTreaty,
  onInspectNation,
}) => {
  const canGovAct = world.playerRole === 'government';
  const myWars = world.activeWars.filter(
    (war) => war.attackerIso === player.isoNum || war.defenderIso === player.isoNum
  );
  const forces = player.forces;
  const mobility = Math.round(landMobility(player.infrastructureQuality) * 100);
  const fuel = Math.round(fuelReadiness(player) * 100);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '9px 11px' }}>
        <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>Comando</div>
        <div style={{ fontSize: 11.5, color: '#cbd5e1', marginTop: 4, lineHeight: 1.45 }}>
          Dichiarare guerra costa {WAR_DECLARE_COST} di Capitale Politico. Ora ne hai {Math.round(player.politicalCapital)}.
          La pace costa 10 e viene rifiutata se stai perdendo e il nemico non è logorato.
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 6, marginTop: 8 }}>
          <Stat label="Terra" value={forces ? Math.round(forces.land) : '—'} />
          <Stat label="Aria" value={forces ? Math.round(forces.air) : '—'} />
          <Stat label="Mare" value={forces ? Math.round(forces.sea) : '—'} />
        </div>
        <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 7, lineHeight: 1.4 }}>
          Infrastrutture {Math.round(player.infrastructureQuality)}: i mezzi di terra rendono al {mobility}%.
          Energia e petrolio: aria e mare rendono al {fuel}%.
        </div>
      </div>

      {myWars.length === 0 && (
        <div style={{ fontSize: 12, color: '#9ea8b3', lineHeight: 1.45 }}>
          Nessun fronte aperto. Dalla scheda di una nazione puoi dichiarare guerra: il costo è scritto sul pulsante.
        </div>
      )}

      {myWars.map((war) => (
        <WarCard
          key={war.id}
          war={war}
          world={world}
          player={player}
          canGovAct={canGovAct}
          onCommit={onCommit}
          onTreaty={onTreaty}
          onInspectNation={onInspectNation}
        />
      ))}

      {world.activeWars.some((war) => war.attackerIso !== player.isoNum && war.defenderIso !== player.isoNum) && (
        <div style={{ fontSize: 11, color: '#9ea8b3' }}>
          Altri conflitti nel mondo: {world.activeWars.filter((war) => war.attackerIso !== player.isoNum && war.defenderIso !== player.isoNum).length}.
          Il loro andamento è nella sezione Mondo.
        </div>
      )}
    </div>
  );
};

function Stat({ label, value }: { label: string; value: string | number }) {
  return (
    <div style={{ background: 'rgba(5, 9, 20, 0.45)', borderRadius: 7, padding: '6px 8px' }}>
      <div style={{ fontSize: 10, color: '#94a3b8' }}>{label}</div>
      <div className="num" style={{ fontSize: 15, fontWeight: 700, color: '#e0dcd0' }}>{value}</div>
    </div>
  );
}

function WarCard({
  war,
  world,
  player,
  canGovAct,
  onCommit,
  onTreaty,
  onInspectNation,
}: {
  war: WarRecord;
  world: WorldState;
  player: Nation;
  canGovAct: boolean;
  onCommit: WarPanelProps['onCommit'];
  onTreaty: WarPanelProps['onTreaty'];
  onInspectNation: (isoNum: string) => void;
}) {
  const enemyIso = war.attackerIso === player.isoNum ? war.defenderIso : war.attackerIso;
  const enemy = world.nations[enemyIso];
  const progress = playerFrontProgress(war, player.isoNum);
  const commit = war.attackerIso === player.isoNum ? war.attackerCommit : war.defenderCommit;
  const days = Math.max(0, world.day - war.startDay);
  const capitulated = war.phase === 'capitulated';
  const playerWon = capitulated && war.winnerIso === player.isoNum;

  if (!enemy || !commit) return null;

  const setBranch = (branch: 'land' | 'air' | 'sea', value: number) => {
    onCommit(war.id, { ...commit, [branch]: value });
  };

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
            {war.attackerIso === player.isoNum ? 'Sei l’attaccante' : 'Sei il difensore'} · {days} giorni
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
        <div style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 4 }}>
          Vince chi porta il fronte a 100, oppure chi resiste finché l’altro cede per logoramento.
          Tuo logoramento {Math.round(player.warExhaustion)}% · loro {Math.round(enemy.warExhaustion)}%.
        </div>
      </div>

      {!capitulated && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginTop: 8 }}>
          {(['land', 'air', 'sea'] as const).map((branch) => (
            <label key={branch} style={{ display: 'grid', gridTemplateColumns: '52px 1fr 32px', gap: 6, alignItems: 'center', fontSize: 11, color: '#e0dcd0' }}>
              <span>{branch === 'land' ? 'Terra' : branch === 'air' ? 'Aria' : 'Mare'}</span>
              <input
                type="range"
                min={0}
                max={100}
                value={commit[branch]}
                disabled={!canGovAct}
                onChange={(event) => setBranch(branch, Number(event.target.value))}
              />
              <span className="num">{commit[branch]}</span>
            </label>
          ))}
          <div style={{ fontSize: 10.5, color: '#9ea8b3' }}>
            Teatro: infrastrutture nemiche {Math.round(enemy.infrastructureQuality)}. Strade scarse rallentano l’avanzata di terra.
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
}
