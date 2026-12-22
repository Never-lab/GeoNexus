import React from 'react';

interface FlagBadgeProps {
  iso2: string;
  size?: number;
}

const V_TRICOLOR: Record<string, [string, string, string]> = {
  IT: ['#009246', '#f8fafc', '#ce2b37'],
  FR: ['#0055a4', '#f8fafc', '#ef4135'],
  BE: ['#111827', '#facc15', '#dc2626'],
  IE: ['#169b62', '#f8fafc', '#ff883e'],
  RO: ['#002b7f', '#fcd116', '#ce1126'],
  MX: ['#006847', '#f8fafc', '#ce1126'],
  NG: ['#008751', '#f8fafc', '#008751'],
  PE: ['#d91023', '#f8fafc', '#d91023'],
  PT: ['#006600', '#006600', '#ff0000'],
};

const H_TRICOLOR: Record<string, [string, string, string]> = {
  DE: ['#111827', '#dd0000', '#ffce00'],
  RU: ['#f8fafc', '#0039a6', '#d52b1e'],
  NL: ['#ae1c28', '#f8fafc', '#21468b'],
  AT: ['#ed2939', '#f8fafc', '#ed2939'],
  HU: ['#cd2a3e', '#f8fafc', '#436f4d'],
  ES: ['#aa151b', '#f1bf00', '#aa151b'],
  IN: ['#ff9933', '#f8fafc', '#138808'],
  AR: ['#74acdf', '#f8fafc', '#74acdf'],
  CO: ['#fcd116', '#003893', '#ce1126'],
  IR: ['#239f40', '#f8fafc', '#da0000'],
  EG: ['#ce1126', '#f8fafc', '#111827'],
  BG: ['#f8fafc', '#00966e', '#d62612'],
  EE: ['#0072ce', '#111827', '#f8fafc'],
  LT: ['#fdb913', '#006a44', '#c1272d'],
  LV: ['#9e3039', '#f8fafc', '#9e3039'],
  LU: ['#ed2939', '#f8fafc', '#00a1de'],
  RS: ['#c6363c', '#0c4076', '#f8fafc'],
  HR: ['#ff0000', '#f8fafc', '#171796'],
  SK: ['#f8fafc', '#0b4ea2', '#ee1c25'],
  SI: ['#f8fafc', '#005da4', '#ed1c24'],
  VE: ['#ffcc00', '#00247d', '#cf142b'],
  TH: ['#a51931', '#2d2a4a', '#a51931'],
};

const H_BICOLOR: Record<string, [string, string]> = {
  UA: ['#0057b7', '#ffd700'],
  PL: ['#f8fafc', '#dc143c'],
  ID: ['#ce1126', '#f8fafc'],
  CZ: ['#f8fafc', '#d7141a'],
};

export const FlagBadge: React.FC<FlagBadgeProps> = ({ iso2, size = 22 }) => {
  const code = (iso2 || '??').toUpperCase();
  const w = Math.round(size * 1.42);
  const h = size;

  const renderSvg = () => {
    if (V_TRICOLOR[code]) {
      const [c1, c2, c3] = V_TRICOLOR[code];
      return (
        <>
          <rect x="0" y="0" width="10" height="20" fill={c1} />
          <rect x="10" y="0" width="10" height="20" fill={c2} />
          <rect x="20" y="0" width="10" height="20" fill={c3} />
        </>
      );
    }
    if (H_TRICOLOR[code]) {
      const [c1, c2, c3] = H_TRICOLOR[code];
      return (
        <>
          <rect x="0" y="0" width="30" height="6.7" fill={c1} />
          <rect x="0" y="6.7" width="30" height="6.7" fill={c2} />
          <rect x="0" y="13.4" width="30" height="6.6" fill={c3} />
        </>
      );
    }
    if (H_BICOLOR[code]) {
      const [c1, c2] = H_BICOLOR[code];
      return (
        <>
          <rect x="0" y="0" width="30" height="10" fill={c1} />
          <rect x="0" y="10" width="30" height="10" fill={c2} />
          {code === 'CZ' && <polygon points="0,0 13,10 0,20" fill="#11457e" />}
        </>
      );
    }
    if (code === 'US') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#f8fafc" />
          {[0, 4, 8, 12, 16].map((y) => (
            <rect key={y} x="0" y={y} width="30" height="2.1" fill="#b91c1c" />
          ))}
          <rect x="0" y="0" width="13" height="10.5" fill="#1e3a8a" />
          <circle cx="4" cy="3.5" r="1" fill="#f8fafc" />
          <circle cx="9" cy="3.5" r="1" fill="#f8fafc" />
          <circle cx="6.5" cy="7" r="1" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'CN') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#de2910" />
          <circle cx="7" cy="6.5" r="3" fill="#ffde00" />
          <circle cx="12.5" cy="3.5" r="0.9" fill="#ffde00" />
          <circle cx="13.5" cy="6.5" r="0.9" fill="#ffde00" />
          <circle cx="12.5" cy="9.5" r="0.9" fill="#ffde00" />
        </>
      );
    }
    if (code === 'GB') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#012169" />
          <line x1="0" y1="0" x2="30" y2="20" stroke="#f8fafc" strokeWidth="3.6" />
          <line x1="30" y1="0" x2="0" y2="20" stroke="#f8fafc" strokeWidth="3.6" />
          <line x1="0" y1="0" x2="30" y2="20" stroke="#c8102e" strokeWidth="1.6" />
          <line x1="30" y1="0" x2="0" y2="20" stroke="#c8102e" strokeWidth="1.6" />
          <rect x="12" y="0" width="6" height="20" fill="#f8fafc" />
          <rect x="0" y="7" width="30" height="6" fill="#f8fafc" />
          <rect x="13.2" y="0" width="3.6" height="20" fill="#c8102e" />
          <rect x="0" y="8.2" width="30" height="3.6" fill="#c8102e" />
        </>
      );
    }
    if (code === 'JP') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#f8fafc" />
          <circle cx="15" cy="10" r="5.5" fill="#bc002d" />
        </>
      );
    }
    if (code === 'BR') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#009c3b" />
          <polygon points="15,2 27,10 15,18 3,10" fill="#ffdf00" />
          <circle cx="15" cy="10" r="4" fill="#002776" />
        </>
      );
    }
    if (code === 'TR') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#e30a17" />
          <circle cx="12.5" cy="10" r="4.5" fill="#f8fafc" />
          <circle cx="14" cy="10" r="3.6" fill="#e30a17" />
          <circle cx="18.8" cy="10" r="1.4" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'CA') {
      return (
        <>
          <rect x="0" y="0" width="8" height="20" fill="#ff0000" />
          <rect x="8" y="0" width="14" height="20" fill="#f8fafc" />
          <rect x="22" y="0" width="8" height="20" fill="#ff0000" />
          <circle cx="15" cy="10" r="3.2" fill="#ff0000" />
        </>
      );
    }
    if (code === 'CH') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#d52b1e" />
          <rect x="13" y="4.5" width="4" height="11" fill="#f8fafc" />
          <rect x="9.5" y="8" width="11" height="4" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'SE' || code === 'NO' || code === 'FI' || code === 'DK') {
      const bg = code === 'SE' ? '#006aa7' : code === 'NO' ? '#ba0c2f' : code === 'DK' ? '#c60c30' : '#f8fafc';
      const fg = code === 'SE' ? '#fecc00' : code === 'FI' ? '#003580' : '#f8fafc';
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill={bg} />
          <rect x="8.5" y="0" width="3.8" height="20" fill={fg} />
          <rect x="0" y="8.1" width="30" height="3.8" fill={fg} />
          {code === 'NO' && (
            <>
              <rect x="9.5" y="0" width="1.8" height="20" fill="#00205b" />
              <rect x="0" y="9.1" width="30" height="1.8" fill="#00205b" />
            </>
          )}
        </>
      );
    }
    if (code === 'KR') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#f8fafc" />
          <path d="M 15 5 A 5 5 0 0 1 15 15 A 2.5 2.5 0 0 1 15 10 A 2.5 2.5 0 0 0 15 5 Z" fill="#cd2e3a" />
          <path d="M 15 15 A 5 5 0 0 1 15 5 A 2.5 2.5 0 0 1 15 10 A 2.5 2.5 0 0 0 15 15 Z" fill="#0047a0" />
        </>
      );
    }
    if (code === 'IL') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#f8fafc" />
          <rect x="0" y="2.2" width="30" height="2.4" fill="#0038b8" />
          <rect x="0" y="15.4" width="30" height="2.4" fill="#0038b8" />
          <polygon points="15,6.5 18.2,12 11.8,12" fill="none" stroke="#0038b8" strokeWidth="1.2" />
          <polygon points="15,13.5 18.2,8 11.8,8" fill="none" stroke="#0038b8" strokeWidth="1.2" />
        </>
      );
    }
    if (code === 'SA' || code === 'PK' || code === 'DZ') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#006c35" />
          {code === 'PK' && <rect x="0" y="0" width="8" height="20" fill="#f8fafc" />}
          {code === 'DZ' && <rect x="15" y="0" width="15" height="20" fill="#f8fafc" />}
          <circle cx="17" cy="10" r="3.4" fill={code === 'DZ' ? '#d21034' : '#f8fafc'} />
        </>
      );
    }
    if (code === 'GR') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#0d5eaf" />
          {[3, 7, 11, 15].map((y) => (
            <rect key={y} x="0" y={y} width="30" height="2" fill="#f8fafc" />
          ))}
          <rect x="0" y="0" width="11" height="11" fill="#0d5eaf" />
          <rect x="4.5" y="0" width="2" height="11" fill="#f8fafc" />
          <rect x="0" y="4.5" width="11" height="2" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'AU' || code === 'NZ') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#00008b" />
          <rect x="0" y="0" width="13" height="10" fill="#012169" />
          <rect x="5.5" y="0" width="2" height="10" fill="#c8102e" />
          <rect x="0" y="4" width="13" height="2" fill="#c8102e" />
          <circle cx="22" cy="7" r="1.3" fill={code === 'NZ' ? '#ef4444' : '#f8fafc'} />
          <circle cx="25" cy="13" r="1.3" fill={code === 'NZ' ? '#ef4444' : '#f8fafc'} />
          <circle cx="19" cy="15" r="1.3" fill={code === 'NZ' ? '#ef4444' : '#f8fafc'} />
        </>
      );
    }
    if (code === 'ZA') {
      return (
        <>
          <rect x="0" y="0" width="30" height="10" fill="#e03c31" />
          <rect x="0" y="10" width="30" height="10" fill="#001489" />
          <polygon points="0,0 13,10 0,20" fill="#111827" />
          <polyline points="0,2 11,10 30,10" fill="none" stroke="#007749" strokeWidth="3.5" />
          <polyline points="0,18 11,10" fill="none" stroke="#007749" strokeWidth="3.5" />
        </>
      );
    }
    if (code === 'VN' || code === 'MA') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#c1272d" />
          <circle cx="15" cy="10" r="3.5" fill={code === 'VN' ? '#ffde00' : '#006233'} />
        </>
      );
    }
    if (code === 'TW') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#fe0000" />
          <rect x="0" y="0" width="14" height="10" fill="#000095" />
          <circle cx="7" cy="5" r="2.6" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'AE' || code === 'QA') {
      return code === 'QA' ? (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#8d1b3d" />
          <rect x="0" y="0" width="9" height="20" fill="#f8fafc" />
        </>
      ) : (
        <>
          <rect x="8" y="0" width="22" height="6.7" fill="#00732f" />
          <rect x="8" y="6.7" width="22" height="6.7" fill="#f8fafc" />
          <rect x="8" y="13.4" width="22" height="6.6" fill="#111827" />
          <rect x="0" y="0" width="8" height="20" fill="#ff0000" />
        </>
      );
    }
    if (code === 'CL') {
      return (
        <>
          <rect x="0" y="0" width="30" height="10" fill="#f8fafc" />
          <rect x="0" y="10" width="30" height="10" fill="#d52b1e" />
          <rect x="0" y="0" width="10" height="10" fill="#0039a6" />
          <circle cx="5" cy="5" r="1.8" fill="#f8fafc" />
        </>
      );
    }
    if (code === 'KZ') {
      return (
        <>
          <rect x="0" y="0" width="30" height="20" fill="#00afca" />
          <circle cx="15" cy="10" r="3.6" fill="#fec50c" />
        </>
      );
    }

    // Crisp fallback styled ISO2 emblem for smaller nations
    return (
      <>
        <rect x="0" y="0" width="30" height="20" fill="#1e293b" />
        <rect x="0" y="0" width="30" height="3" fill="#38bdf8" />
        <text
          x="15"
          y="14"
          textAnchor="middle"
          fill="#e2e8f0"
          fontSize="9.5"
          fontWeight="800"
          fontFamily="Segoe UI, sans-serif"
        >
          {code}
        </text>
      </>
    );
  };

  return (
    <svg
      viewBox="0 0 30 20"
      width={w}
      height={h}
      style={{
        display: 'inline-block',
        verticalAlign: 'middle',
        borderRadius: 3,
        boxShadow: '0 0 0 1px rgba(255,255,255,0.22)',
        flexShrink: 0,
      }}
      aria-label={code}
    >
      {renderSvg()}
    </svg>
  );
};
