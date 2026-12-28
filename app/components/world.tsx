import { text } from "../de";
import {
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { Crosshair, Leaf, Minus, Plus } from "lucide-react";
import { cities, type Game, routes, rules } from "../game";

const zoomLevels = [1, 1.5, 2.2, 3.2];
const wheelStep = 50;
const mapWidth = 3800,
  mapHeight = 1500;
const points = cities.map(({ lng, lat }) => ({
  x: (lng + 190) * 10,
  y: (87 - lat) * 10,
}));
const towerSites = [
  [2830, 473],
  [2883, 447],
  [2922, 475],
  [2970, 464],
  [3012, 487],
  [3059, 457],
  [3099, 472],
];
const wall =
  "M2830 473 Q2843 476 2857 455 T2883 447 C2900 443 2890 479 2922 475 S2946 448 2970 464 L2994 470 Q3003 492 3012 487 C3040 488 3027 456 3059 457 Q3087 460 3099 472";
const mapLabels = [
  ["PAZIFIK", 12, 72],
  ["ATLANTIK", 38, 46],
  ["INDISCHER OZEAN", 72, 81],
] as const;

function Landmarks() {
  return (
    <g className="landmarks">
      <g>
        <title>{text.greatWall}</title>
        <path d={wall} stroke="#493b30" strokeWidth="13" fill="none" />
        <path
          d={wall}
          stroke="#ddd3b1"
          strokeWidth="7"
          fill="none"
          transform="translate(0 -3)"
        />
        <path
          d={wall}
          stroke="#72604c"
          strokeWidth="3"
          strokeDasharray="4 5"
          fill="none"
          transform="translate(0 -5)"
        />
        {towerSites.map(([x, y]) => (
          <g
            key={x}
            transform={`translate(${x} ${y})`}
            stroke="#443931"
            strokeWidth="2"
          >
            <path d="M-9 4L-8-14H8L9 4Z" fill="#c1aa84" />
            <path d="M-10-13L0-22 11-13Z" fill="#7e4432" />
            <path d="M-3 4V-5H3V4" fill="#40372e" />
          </g>
        ))}
      </g>
      <g transform="translate(2210 570)">
        <title>{text.pyramids}</title>
        {[
          [-27, -4, 0.77],
          [12, 7, 1],
          [49, 8, 0.6],
        ].map(([x, y, s]) => (
          <g key={x} transform={`translate(${x} ${y}) scale(${s})`}>
            <path fill="#916c44" d="M0-38L45-6 0 11 -24 0Z" />
            <path
              fill="#fff0b0"
              stroke="#997546"
              strokeWidth="2"
              d="M0-38L0 11 -24 0Z"
            />
            <path fill="#cc985b" d="M0-38V11L24 0Z" />
          </g>
        ))}
      </g>
    </g>
  );
}

function Routes({ selected, game }: { selected: number; game: Game | null }) {
  return (
    <svg
      className="routes"
      viewBox={`0 0 ${mapWidth} ${mapHeight}`}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <Landmarks />
      {routes.map(([a, b]) => {
        const highlight = a === selected || b === selected;
        const from = (game?.support[a] ?? 0) >= rules.spread;
        const to = (game?.support[b] ?? 0) >= rules.spread;
        if (!highlight && !from && !to) return null;
        const start = points[to && !from ? b : a];
        const end = points[to && !from ? a : b];
        const midX = (start.x + end.x) / 2,
          midY = (start.y + end.y) / 2;
        const bend = Math.hypot(end.x - start.x, end.y - start.y) * 0.19;
        const d = `M${start.x} ${start.y} Q${midX - bend * 0.38} ${midY - bend} ${end.x} ${end.y}`;
        return (
          <g
            key={a + "-" + b}
            className={
              from && to ? "flow both" : from || to ? "flow" : "preview"
            }
          >
            <path className="track" d={d} />
            <path className="line" d={d} />
          </g>
        );
      })}
    </svg>
  );
}

type WorldProps = {
  selected: number;
  select: (id: number) => void;
  game: Game | null;
};

export function World({ selected, select, game }: WorldProps) {
  const view = useRef<HTMLDivElement>(null);
  const marker = useRef<HTMLButtonElement>(null);
  const drag = useRef<{
    x: number;
    y: number;
    left: number;
    top: number;
  } | null>(null);
  const [zoom, setZoom] = useState(0);
  const anchor = useRef<{ left: number; top: number } | null>(null);

  function changeZoom(next: number, x: number, y: number) {
    const box = view.current;
    if (!box || zoomLevels[next] === undefined) return;
    const ratio = zoomLevels[next] / zoomLevels[zoom];
    anchor.current = {
      left: (box.scrollLeft + x) * ratio - x,
      top: (box.scrollTop + y) * ratio - y,
    };
    setZoom(next);
  }

  function zoomBy(step: number) {
    const box = view.current!;
    changeZoom(zoom + step, box.clientWidth / 2, box.clientHeight / 2);
  }

  function center() {
    const el = marker.current,
      box = view.current;
    if (el && box) {
      box.scrollTo({
        left: el.offsetLeft - box.clientWidth / 2,
        top: el.offsetTop - box.clientHeight / 2,
      });
    }
  }

  useLayoutEffect(() => {
    center();
    const observer = new ResizeObserver(center);
    observer.observe(view.current!);
    return () => observer.disconnect();
  }, [selected]);

  useLayoutEffect(() => {
    if (anchor.current) view.current?.scrollTo(anchor.current);
    anchor.current = null;
  }, [zoom]);

  const wheel = useEffectEvent((event: WheelEvent) => {
    if (
      event.ctrlKey ||
      event.shiftKey ||
      Math.abs(event.deltaY) < wheelStep ||
      event.deltaX
    )
      return;
    event.preventDefault();
    const box = view.current!.getBoundingClientRect();
    changeZoom(
      zoom - Math.sign(event.deltaY),
      event.clientX - box.left,
      event.clientY - box.top,
    );
  });
  useEffect(() => {
    const box = view.current!;
    const handleWheel = (event: WheelEvent) => wheel(event);
    box.addEventListener("wheel", handleWheel, { passive: false });
    return () => box.removeEventListener("wheel", handleWheel);
  }, []);

  return (
    <>
      <div
        className="viewport"
        ref={view}
        onPointerDown={(e) => {
          if (
            e.pointerType !== "mouse" ||
            (e.target as Element).closest("button")
          )
            return;
          const el = e.currentTarget;
          el.setPointerCapture(e.pointerId);
          drag.current = {
            x: e.clientX,
            y: e.clientY,
            left: el.scrollLeft,
            top: el.scrollTop,
          };
        }}
        onPointerMove={(e) => {
          const start = drag.current;
          if (start)
            e.currentTarget.scrollTo(
              start.left + start.x - e.clientX,
              start.top + start.y - e.clientY,
            );
        }}
        onLostPointerCapture={() => (drag.current = null)}
      >
        <div
          className="map"
          style={{ "--scale": zoomLevels[zoom] } as React.CSSProperties}
        >
          {mapLabels.map(([name, x, y]) => (
            <span
              className="water-label"
              key={name}
              style={{ left: x + "%", top: y + "%" }}
            >
              {name}
            </span>
          ))}
          <Routes selected={selected} game={game} />
          {cities.map(({ name }, id) => {
            const active = selected === id,
              value = game?.support[id] ?? 0;
            return (
              <button
                key={name}
                ref={active ? marker : undefined}
                className={`city ${active ? "selected" : ""} ${value ? "reached" : ""}`}
                aria-pressed={active}
                onClick={() => select(id)}
                style={{
                  left: (points[id].x / mapWidth) * 100 + "%",
                  top: (points[id].y / mapHeight) * 100 + "%",
                }}
              >
                <span className="dot">
                  {active && <Leaf strokeWidth={2.6} size={19} />}
                </span>
                {!!game?.gains[id] && (
                  <span
                    className="gain"
                    key={game.monthsPlayed}
                    aria-hidden="true"
                  >
                    +{game.gains[id]}
                  </span>
                )}
                <span className="tag">
                  {name}
                  {game && <b>{value} %</b>}
                </span>
              </button>
            );
          })}
        </div>
      </div>
      <aside className="zoom">
        <button
          aria-label={text.zoomIn}
          disabled={zoom === zoomLevels.length - 1}
          onClick={() => zoomBy(1)}
        >
          <Plus />
        </button>
        <button
          aria-label={text.zoomOut}
          disabled={!zoom}
          onClick={() => zoomBy(-1)}
        >
          <Minus />
        </button>
        <button aria-label={text.center} onClick={center}>
          <Crosshair />
        </button>
      </aside>
    </>
  );
}
