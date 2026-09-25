// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import type { FlightClusterSignal } from "@/data/flights";

const bounds = { latMin: 35, latMax: 61, lngMin: -11, lngMax: 31 };
const viewWidth = 600;
const viewHeight = 460;

function project(lat: number, lng: number): { x: number; y: number } {
  const x = ((lng - bounds.lngMin) / (bounds.lngMax - bounds.lngMin)) * viewWidth;
  const y = ((bounds.latMax - lat) / (bounds.latMax - bounds.latMin)) * viewHeight;
  return { x, y };
}

function headingPoint(x: number, y: number, headingDegrees: number, length: number): { x: number; y: number } {
  const radians = (headingDegrees * Math.PI) / 180;
  return { x: x + Math.sin(radians) * length, y: y - Math.cos(radians) * length };
}

type FlightClusterMapProps = {
  clusters: FlightClusterSignal[];
};

export function FlightClusterMap({ clusters }: FlightClusterMapProps) {
  return (
    <svg viewBox={`0 0 ${viewWidth} ${viewHeight}`} className="h-full w-full">
      <rect x={0} y={0} width={viewWidth} height={viewHeight} fill="#101113" rx={12} />
      {Array.from({ length: 6 }).map((_, index) => (
        <line
          key={`v-${index}`}
          x1={(viewWidth / 6) * index}
          y1={0}
          x2={(viewWidth / 6) * index}
          y2={viewHeight}
          stroke="#232428"
          strokeWidth={1}
        />
      ))}
      {Array.from({ length: 5 }).map((_, index) => (
        <line
          key={`h-${index}`}
          x1={0}
          y1={(viewHeight / 5) * index}
          x2={viewWidth}
          y2={(viewHeight / 5) * index}
          stroke="#232428"
          strokeWidth={1}
        />
      ))}
      {clusters.map((cluster) => {
        const { x, y } = project(cluster.lat, cluster.lng);
        const tip = headingPoint(x, y, cluster.headingDegrees, 16);
        const radius = 4 + Math.min(cluster.aircraftCount, 12);
        return (
          <g key={cluster.location}>
            <circle cx={x} cy={y} r={radius} fill="#34d399" fillOpacity={0.18} stroke="#34d399" strokeWidth={1} />
            <line x1={x} y1={y} x2={tip.x} y2={tip.y} stroke="#34d399" strokeWidth={2} />
            <circle cx={x} cy={y} r={2.5} fill="#34d399" />
            <text x={x + radius + 6} y={y + 3} fill="#a1a1aa" fontSize={10} fontFamily="monospace">
              {cluster.location} &middot; {cluster.aircraftCount}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
