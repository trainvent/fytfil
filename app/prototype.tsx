"use client";

import { text } from "./de";
import { useEffect, useRef, useState } from "react";
import {
  ArrowRight,
  BusFront,
  CalendarDays,
  ChevronLeft,
  ChevronRight,
  CircleHelp,
  Earth,
  MapPin,
  Maximize,
  Minimize,
  Network,
  RotateCcw,
  Store,
  Utensils,
  X,
} from "lucide-react";
import { World } from "./components/world";
import {
  type Action,
  type Game,
  available,
  cities,
  globalShare,
  neighbors,
  play,
  result,
  rules,
  startGame,
} from "./game";

const berlin = cities.findIndex((city) => city.name === "Berlin");
const campaigns = [
  {
    id: "festival",
    name: "Streetfood",
    icon: Store,
    effect: `+${rules.festival} vor Ort`,
  },
  {
    id: "canteen",
    name: "Vegane Mensa",
    icon: Utensils,
    effect: `+${rules.canteen} pro Monat`,
  },
  {
    id: "tour",
    name: "Städtetour",
    icon: BusFront,
    effect: `+${rules.tour} je Zielstadt`,
  },
] as const;
const format = (value: number) =>
  value.toLocaleString("de-DE", { maximumFractionDigits: 1 });

function Guide() {
  return (
    <>
      <h2>So spielst du</h2>
      <p>
        Erreiche in {rules.months} Monaten einen veganen Anteil von{" "}
        {rules.target} % im Schnitt über alle {cities.length} Städte. Jede Stadt
        zählt gleich viel.
      </p>
      <p>
        Du startest mit {rules.initial} % in einer Stadt. Wähle jeden Monat eine
        Aktion in einer Stadt mit veganer Community. Alle Zugewinne zählen in
        Prozentpunkten.
      </p>
      <ul>
        <li>
          <b>Streetfood</b> bringt sofort {rules.festival} Punkte vor Ort.
        </li>
        <li>
          <b>Vegane Mensa</b> bringt ab sofort jeden Monat {rules.canteen}{" "}
          Punkte. Pro Stadt kannst du eine eröffnen.
        </li>
        <li>
          <b>Städtetour</b> bringt jeder direkt verbundenen Stadt {rules.tour}{" "}
          Punkte. Dafür brauchst du vor Ort {rules.tourMinimum} %.
        </li>
      </ul>
      <p>
        Ab {rules.spread} % wächst jede verbundene Stadt automatisch um einen
        Punkt pro Monat. Die grünen Linien zeigen dir, wo das schon passiert.
      </p>
      <small>Alle Zahlen sind erfundene Spielwerte.</small>
    </>
  );
}

export default function Home() {
  const [selected, select] = useState(berlin);
  const [game, setGame] = useState<Game | null>(null);
  const [modal, setModal] = useState<"guide" | "restart" | "end">("guide");
  const [fullscreen, setFullscreen] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const city = cities[selected];
  const local = game?.support[selected] ?? 0;
  const destinations = neighbors[selected];
  const share = game ? globalShare(game) : 0;
  const ended = game && result(game) !== "playing";

  function show(view: typeof modal) {
    setModal(view);
    dialog.current?.showModal();
  }
  function reset() {
    setGame(null);
    dialog.current?.close();
  }
  function step(direction: number) {
    select((selected + direction + cities.length) % cities.length);
  }
  function campaign(id: Action) {
    if (!game) return;
    const next = play(game, selected, id);
    setGame(next);
    if (result(next) !== "playing") show("end");
  }
  useEffect(() => {
    const sync = () => setFullscreen(!!document.fullscreenElement);
    document.addEventListener("fullscreenchange", sync);
    return () => document.removeEventListener("fullscreenchange", sync);
  }, []);
  async function toggleFullscreen() {
    if (document.fullscreenElement) await document.exitFullscreen();
    else if (document.fullscreenEnabled)
      await document.documentElement.requestFullscreen();
  }
  const sources = destinations.filter((id) => game?.support[id]);
  const connected = sources.length ? sources : destinations;

  return (
    <main className={game ? "playing" : ""}>
      <World game={game} selected={selected} select={select} />
      <header>
        <div className="brand">
          <span />
          FYT<span className="accent">FIL</span>
        </div>
        {!game ? (
          <div className="mission">
            <h1>{text.startCity}</h1>
            <p>
              {text.missionStart} <strong>{text.missionGoal}</strong>{" "}
              {text.missionEnd}
            </p>
          </div>
        ) : (
          <div className="score" aria-live="polite">
            <div>
              <CalendarDays />
              <span>
                {text.month}{" "}
                <b>
                  {game.monthsPlayed + (ended ? 0 : 1)} / {rules.months}
                </b>
              </span>
            </div>
            <div>
              <Earth />
              <span>
                {text.vegan}{" "}
                <b>
                  {format(share)} / {rules.target} %
                </b>
              </span>
              <progress
                aria-label={text.goal}
                value={share}
                max={rules.target}
              />
            </div>
          </div>
        )}
        <nav>
          {game && (
            <button aria-label={text.restart} onClick={() => show("restart")}>
              <RotateCcw />
            </button>
          )}
          <button aria-label={text.guide} onClick={() => show("guide")}>
            <CircleHelp />
          </button>
          <button
            className="expand"
            aria-label={text.fullscreen}
            onClick={toggleFullscreen}
          >
            {fullscreen ? <Minimize /> : <Maximize />}
          </button>
        </nav>
      </header>
      <section className="dock">
        <div className="picker">
          <button aria-label={text.previous} onClick={() => step(-1)}>
            <ChevronLeft />
          </button>
          <div aria-live="polite">
            <small>{city.country}</small>
            <h2>
              {city.name}
              {game && <em> {local} %</em>}
            </h2>
          </div>
          <button aria-label={text.next} onClick={() => step(1)}>
            <ChevronRight />
          </button>
        </div>
        {!game ? (
          <>
            <div className="connections">
              <Network />
              <div>
                <b>
                  {destinations.length} {text.connections}
                </b>
                <span>
                  {destinations.map((i) => cities[i].name).join(" · ")}
                </span>
              </div>
            </div>
            <button
              className="primary"
              onClick={() => setGame(startGame(selected))}
            >
              {text.start} <ArrowRight />
            </button>
          </>
        ) : ended ? (
          <button className="primary" onClick={() => show("end")}>
            {text.result} <ArrowRight />
          </button>
        ) : !local ? (
          <div className="offline">
            <MapPin />
            <div>
              <b>{text.empty}</b>
              <span>{text.reachVia(connected.map((i) => cities[i].name))}</span>
            </div>
          </div>
        ) : (
          <div className="actions">
            {campaigns.map(({ id, name, icon: Icon, effect }) => {
              const disabled = !available(game, selected, id);
              let detail: string = effect;
              if (disabled) {
                if (id === "tour")
                  detail =
                    local < rules.tourMinimum ? text.tourLocked : text.full;
                else
                  detail =
                    id === "canteen" && game.canteens[selected]
                      ? text.opened
                      : text.full;
              }
              return (
                <button
                  key={id}
                  disabled={disabled}
                  onClick={() => campaign(id)}
                >
                  <Icon />
                  <span>
                    {name}
                    <small>{detail}</small>
                  </span>
                </button>
              );
            })}
          </div>
        )}
      </section>
      <dialog
        ref={dialog}
        aria-label={modal === "guide" ? text.guide : text.campaign}
      >
        <button
          className="close"
          aria-label={text.close}
          onClick={() => dialog.current?.close()}
        >
          <X />
        </button>
        {modal === "guide" ? (
          <Guide />
        ) : modal === "end" && game ? (
          <>
            <small>{text.after(game.monthsPlayed)}</small>
            <h2>{result(game) === "won" ? text.won : text.lost}</h2>
            <p>
              {text.worldwide} <strong>{format(share)} %</strong>{" "}
              {text.reach(game.support.filter(Boolean).length)}
            </p>
            <button className="primary" onClick={reset}>
              {text.replay} <RotateCcw />
            </button>
          </>
        ) : (
          <>
            <h2>{text.restartTitle}</h2>
            <p>{text.warning}</p>
            <button className="primary" onClick={reset}>
              {text.restart} <RotateCcw />
            </button>
          </>
        )}
      </dialog>
    </main>
  );
}
