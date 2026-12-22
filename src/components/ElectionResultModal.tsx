import React from 'react';
import { Award, CheckCircle2, Crown, Shield, Users, Vote } from 'lucide-react';
import { getCareerRankMeta } from '../engine/campaign';
import { ElectionResultReport, Nation, PlayerCareerState } from '../engine/types';
import { ParliamentHemicycle } from './ParliamentHemicycle';
import { PoliticianPortrait } from './PoliticianPortrait';
import { FlagBadge } from './FlagBadge';

export interface ElectionResultModalProps {
  report: ElectionResultReport;
  nation: Nation;
  career?: PlayerCareerState;
  onContinue: () => void;
}

export const ElectionResultModal: React.FC<ElectionResultModalProps> = ({
  report,
  nation,
  career,
  onContinue,
}) => {
  const wonFromOpposition = report.playerWon && report.prevRole === 'opposition';
  const retainedGov = report.playerWon && report.prevRole === 'government';
  const lostGov = !report.playerWon && report.prevRole === 'government';

  const headline = wonFromOpposition
    ? 'VITTORIA STORICA — SALI AL GOVERNO!'
    : retainedGov
      ? 'MANDATO CONFERMATO ALLE URNE!'
      : lostGov
        ? 'SVOLTA ELETTORALE — PASSI ALL’OPPOSIZIONE'
        : 'SCRUTINIO CONCLUSO — RIMANI ALL’OPPOSIZIONE';

  const subtitle = wonFromOpposition
    ? `La tua campagna elettorale ha conquistato la maggioranza in ${report.nationName}. Ora guidi il Governo e il Consiglio dei Ministri!`
    : retainedGov
      ? `Gli elettori rinnovano la fiducia alla tua coalizione (${report.coalitionSeats}/${report.totalSeats} seggi).`
      : lostGov
        ? `La nuova maggioranza è formata da ${report.winningCoalitionNames}. Continua la tua carriera dall’opposizione per riconquistare il Paese!`
        : `La maggioranza va a ${report.winningCoalitionNames}. Continua a crescere nei sondaggi per la prossima sfida elettorale.`;

  const leaderPol =
    (nation.politicians ?? []).find((p) => p.id === report.newLeaderId) ??
    (nation.politicians ?? []).find((p) => p.ministryId === 'head_of_government') ??
    null;

  const rankTitle = career ? getCareerRankMeta(career.rank).title : null;

  return (
    <div className="modal-backdrop" style={{ zIndex: 96 }}>
      <div
        className="modal-dialog modal-dialog--wide"
        role="dialog"
        aria-modal="true"
        aria-label="Risultati Notte Elettorale"
        style={{
          width: 'min(740px, calc(100vw - 32px))',
          background: 'rgba(18, 23, 29, 0.98)',
          border: report.playerWon
            ? '1px solid rgba(200, 174, 116, 0.72)'
            : '1px solid rgba(194, 93, 93, 0.55)',
          maxHeight: 'calc(100vh - 36px)',
          overflowY: 'auto',
        }}
      >
        {/* Top Accent Strip */}
        <div
          style={{
            height: 4,
            background: report.playerWon
              ? 'linear-gradient(90deg, rgba(110,168,125,0.4), #c8ae74 50%, rgba(110,168,125,0.4))'
              : 'linear-gradient(90deg, rgba(194,93,93,0.35), #c25d5d 50%, rgba(194,93,93,0.35))',
          }}
        />

        {/* Header */}
        <div
          className="modal-header"
          style={{
            background: report.playerWon
              ? 'linear-gradient(180deg, rgba(200, 174, 116, 0.14), rgba(18, 23, 29, 0.1))'
              : 'linear-gradient(180deg, rgba(194, 93, 93, 0.14), rgba(18, 23, 29, 0.1))',
            padding: '16px 20px 14px',
            alignItems: 'flex-start',
            gap: 14,
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
            <FlagBadge iso2={nation.iso2} size={30} />
            <div>
              <div
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 6,
                  fontSize: 10.5,
                  fontWeight: 800,
                  letterSpacing: '0.12em',
                  textTransform: 'uppercase',
                  color: report.playerWon ? '#e5d4a6' : '#e08b8b',
                }}
              >
                <Vote size={12} /> Notte Elettorale · {report.dateStr} · Affluenza {report.turnoutPct}%
              </div>
              <h2
                style={{
                  margin: '3px 0 0',
                  fontSize: 20,
                  fontFamily: 'Georgia, "Palatino Linotype", serif',
                  color: '#ece7da',
                }}
              >
                {headline}
              </h2>
              <p style={{ margin: '4px 0 0', fontSize: 12, color: '#9ea8b3', lineHeight: 1.4 }}>
                {subtitle}
              </p>
            </div>
          </div>
        </div>

        {/* Body */}
        <div className="modal-body" style={{ padding: '14px 20px 16px', gap: 12 }}>
          {/* New Leader + Career Summary */}
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: '1.35fr 1fr',
              gap: 10,
            }}
          >
            <div
              style={{
                background: 'rgba(13, 17, 22, 0.78)',
                border: '1px solid rgba(200, 174, 116, 0.34)',
                borderRadius: 8,
                padding: '10px 12px',
                display: 'flex',
                alignItems: 'center',
                gap: 11,
              }}
            >
              {leaderPol && (
                <PoliticianPortrait politician={leaderPol} iso2={nation.iso2} size={52} />
              )}
              <div style={{ minWidth: 0 }}>
                <div style={{ fontSize: 10, fontWeight: 700, textTransform: 'uppercase', color: '#c8ae74' }}>
                  <Crown size={11} style={{ verticalAlign: '-1px', marginRight: 4 }} />
                  Nuovo Capo del Governo
                </div>
                <div style={{ fontSize: 15, fontWeight: 700, color: '#ece7da', marginTop: 1 }}>
                  {report.newLeaderName}
                </div>
                <div style={{ fontSize: 11, color: '#9aa4ae', marginTop: 2 }}>
                  Coalizione: <strong style={{ color: '#dfd0a6' }}>{report.winningCoalitionNames}</strong>
                </div>
              </div>
            </div>

            <div
              style={{
                background: 'rgba(13, 17, 22, 0.78)',
                border: '1px solid rgba(154, 165, 177, 0.2)',
                borderRadius: 8,
                padding: '10px 12px',
                display: 'flex',
                flexDirection: 'column',
                justifyContent: 'center',
                gap: 5,
              }}
            >
              <div style={{ fontSize: 10, fontWeight: 700, textTransform: 'uppercase', color: '#9aa4ae' }}>
                <Award size={11} style={{ verticalAlign: '-1px', marginRight: 4, color: '#c8ae74' }} />
                Esito Carriera Politica
              </div>
              <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                {rankTitle ?? (report.playerWon ? 'Capo del Governo' : 'Opposizione')}
              </div>
              <div className="num" style={{ fontSize: 11.5, color: '#74a882', fontWeight: 700 }}>
                +{report.careerXpEarned} XP Carriera · Maggioranza {report.coalitionSeats}/{report.totalSeats}
              </div>
            </div>
          </div>

          {/* New Parliament Hemicycle */}
          <ParliamentHemicycle parties={nation.parties} totalSeats={nation.totalSeats} />

          {/* Detailed Party Breakdown */}
          <div
            style={{
              background: 'rgba(13, 17, 22, 0.72)',
              border: '1px solid rgba(154, 165, 177, 0.16)',
              borderRadius: 8,
              padding: '10px 12px',
              display: 'flex',
              flexDirection: 'column',
              gap: 6,
            }}
          >
            <div style={{ fontSize: 11, fontWeight: 800, textTransform: 'uppercase', color: '#c8ae74' }}>
              Risultati Ufficiali per Partito (Soglia {report.majorityNeeded} seggi)
            </div>
            {report.partyOutcomes.map((p) => {
              const seatDiff = p.seats - p.prevSeats;
              return (
                <div
                  key={p.partyId}
                  style={{
                    display: 'grid',
                    gridTemplateColumns: '1.8fr 0.8fr 0.9fr 0.9fr',
                    alignItems: 'center',
                    gap: 8,
                    padding: '6px 8px',
                    borderRadius: 6,
                    background: p.isPlayerParty ? 'rgba(200, 174, 116, 0.12)' : 'rgba(20, 25, 32, 0.68)',
                    border: p.isPlayerParty
                      ? '1px solid rgba(200, 174, 116, 0.45)'
                      : '1px solid rgba(154, 165, 177, 0.1)',
                    fontSize: 11.5,
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 7, minWidth: 0 }}>
                    <span
                      style={{
                        width: 9,
                        height: 9,
                        borderRadius: '50%',
                        background: p.color,
                        flexShrink: 0,
                      }}
                    />
                    <span
                      style={{
                        fontWeight: p.isPlayerParty ? 700 : 600,
                        color: '#ece7da',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {p.partyName} {p.isPlayerParty ? '(TU)' : ''}
                    </span>
                  </div>
                  <div className="num" style={{ textAlign: 'right', color: '#d8d2c3', fontWeight: 700 }}>
                    {p.supportPct.toFixed(1)}%
                  </div>
                  <div className="num" style={{ textAlign: 'right', color: '#ece7da', fontWeight: 700 }}>
                    {p.seats} seggi{' '}
                    <span
                      style={{
                        fontSize: 10,
                        color: seatDiff > 0 ? '#74a882' : seatDiff < 0 ? '#c76868' : '#7c8691',
                      }}
                    >
                      ({seatDiff >= 0 ? `+${seatDiff}` : seatDiff})
                    </span>
                  </div>
                  <div style={{ textAlign: 'right' }}>
                    <span
                      style={{
                        fontSize: 10,
                        fontWeight: 700,
                        padding: '2px 7px',
                        borderRadius: 4,
                        background: p.inCoalition
                          ? 'rgba(110, 168, 125, 0.18)'
                          : 'rgba(154, 165, 177, 0.12)',
                        color: p.inCoalition ? '#85be93' : '#9aa4ae',
                      }}
                    >
                      {p.inCoalition ? 'Maggioranza' : 'Opposizione'}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>

          {/* Activated Promises when winning */}
          {report.playerWon && report.activatedPromises.length > 0 && (
            <div
              style={{
                background: 'rgba(110, 168, 125, 0.1)',
                border: '1px solid rgba(110, 168, 125, 0.35)',
                borderRadius: 8,
                padding: '9px 12px',
              }}
            >
              <div style={{ fontSize: 11, fontWeight: 700, color: '#85be93', marginBottom: 4 }}>
                <CheckCircle2 size={12} style={{ verticalAlign: '-2px', marginRight: 5 }} />
                Promesse Elettorali Attivate per il Nuovo Mandato (12 mesi):
              </div>
              <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                {report.activatedPromises.map((title) => (
                  <span
                    key={title}
                    style={{
                      fontSize: 11,
                      padding: '3px 8px',
                      borderRadius: 5,
                      background: 'rgba(13, 17, 22, 0.72)',
                      border: '1px solid rgba(200, 174, 116, 0.32)',
                      color: '#ece7da',
                    }}
                  >
                    {title}
                  </span>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div
          className="modal-footer"
          style={{
            justifyContent: 'flex-end',
            background: 'rgba(13, 17, 22, 0.94)',
            padding: '12px 20px',
          }}
        >
          <button className="btn btn-primary" style={{ padding: '10px 18px', fontSize: 13 }} onClick={onContinue}>
            {report.playerWon ? (
              <>
                <Shield size={14} /> Insediati al Governo
              </>
            ) : (
              <>
                <Users size={14} /> Prosegui all’Opposizione
              </>
            )}
          </button>
        </div>
      </div>
    </div>
  );
};
