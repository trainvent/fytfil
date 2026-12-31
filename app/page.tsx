"use client";

import { useEffect, useRef, useState } from "react";
import Image from "next/image";
import Link from "next/link";
import {
  ArrowLeft,
  ArrowRight,
  BookOpen,
  CalendarDays,
  Heart,
  MapPin,
  Maximize,
  Minimize,
  Pause,
  Play,
  UserRound,
  X,
} from "lucide-react";
import { cities, rules } from "./game";
import Brand from "./components/brand";
import Planet from "./components/planet";
import styles from "./poster.module.css";

const copy = {
  category: "Rundenbasierte Strategie",
  title: "Mach die Welt",
  emphasis: "grün.",
  pitch: `Deine Bewegung beginnt in einer Stadt. Schaffst du es, in ${rules.years} Jahren ${rules.target} % der Welt für Veganismus zu gewinnen?`,
  play: "Prototyp spielen",
  support: "Unterstützen",
  guide: "So spielst du",
  pause: "Animation anhalten",
  resume: "Animation fortsetzen",
  expand: "Vollbild",
  shrink: "Vollbild verlassen",
  close: "Schließen",
  previous: "Zurück",
  next: "Weiter",
};
const facts = [
  { icon: UserRound, label: "Einzelspieler" },
  { icon: MapPin, label: `${cities.length} Städte` },
  { icon: CalendarDays, label: `${rules.years} Jahreszüge` },
];
const slides = [
  {
    title: "Wähle deine Startstadt",
    image: "/start-city.webp",
    alt: "Globus mit Berlin als Startstadt und vier direkten Verbindungen",
    description: `In deiner ersten Stadt leben ${rules.initial} % der Menschen vegan. Die weißen Linien zeigen, welche Städte du von dort direkt erreichst.`,
  },
  {
    title: "Plane deine Kampagne",
    image: "/campaign.webp",
    alt: "Streetfood, vegane Mensa, Städtetour und Initiativen",
    description: `Jede Runde ist ein Jahr. Veranstalte ein Streetfood-Fest, eröffne eine Mensa oder gründe eine Initiative. Ab ${rules.tourMinimum} % kannst du auf Städtetour gehen.`,
  },
  {
    title: "Erreiche neue Kontinente",
    image: "/routes.webp",
    alt: "Grüne Routen zwischen den Städten der Bewegung",
    description: `Ab ${rules.spread} % in einer Stadt wächst die Bewegung in ihren Nachbarstädten von allein. Du gewinnst, wenn nach spätestens ${rules.years} Jahren im Schnitt ${rules.target} % vegan leben.`,
  },
];
const prototypeUrl = "/prototyp";
const supportUrl = "/donate";

function PlayLink() {
  return (
    <Link href={prototypeUrl} className={styles.play}>
      <Play fill="currentColor" aria-hidden="true" />
      {copy.play}
    </Link>
  );
}

function Walkthrough() {
  const ref = useRef<HTMLDialogElement>(null);
  const [index, setIndex] = useState(0);
  const slide = slides[index];
  const last = index === slides.length - 1;
  return (
    <>
      <button
        className={styles.guide}
        onClick={() => {
          setIndex(0);
          ref.current?.showModal();
        }}
      >
        <BookOpen aria-hidden="true" />
        {copy.guide}
      </button>
      <dialog
        className={styles.gallery}
        ref={ref}
        aria-label={copy.guide}
        onKeyDown={(e) => {
          if (e.key === "ArrowLeft" && index > 0) setIndex(index - 1);
          if (e.key === "ArrowRight" && !last) setIndex(index + 1);
        }}
      >
        <div className={styles.galleryHead}>
          <span>
            {copy.guide} · {index + 1} / {slides.length}
          </span>
          <button aria-label={copy.close} onClick={() => ref.current?.close()}>
            <X />
          </button>
        </div>
        <Image
          src={slide.image}
          alt={slide.alt}
          width={1440}
          height={900}
          unoptimized
        />
        <div aria-live="polite">
          <h2>{slide.title}</h2>
          <p>{slide.description}</p>
        </div>
        <div className={styles.steps}>
          <button disabled={!index} onClick={() => setIndex(index - 1)}>
            <ArrowLeft />
            {copy.previous}
          </button>
          {last ? (
            <PlayLink />
          ) : (
            <button className={styles.play} onClick={() => setIndex(index + 1)}>
              {copy.next}
              <ArrowRight />
            </button>
          )}
        </div>
      </dialog>
    </>
  );
}

export default function Home() {
  const [paused, setPaused] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [supportsFullscreen, setSupportsFullscreen] = useState(false);
  useEffect(() => {
    const sync = () => {
      setFullscreen(!!document.fullscreenElement);
      setSupportsFullscreen(document.fullscreenEnabled);
    };
    sync();
    document.addEventListener("fullscreenchange", sync);
    return () => document.removeEventListener("fullscreenchange", sync);
  }, []);
  const motionLabel = paused ? copy.resume : copy.pause;
  const screenLabel = fullscreen ? copy.shrink : copy.expand;
  return (
    <main className={styles.poster} data-paused={paused}>
      <Planet />
      <header className={styles.masthead}>
        <Brand />
        <div className={styles.controls}>
          <Link
            className={styles.support}
            href={supportUrl}
            aria-label={copy.support}
            title={copy.support}
          >
            <Heart aria-hidden="true" />
            <span>{copy.support}</span>
          </Link>
          <button
            className={styles.motion}
            aria-label={motionLabel}
            title={motionLabel}
            onClick={() => setPaused(!paused)}
          >
            {paused ? <Play /> : <Pause />}
          </button>
          {supportsFullscreen && (
            <button
              aria-label={screenLabel}
              title={screenLabel}
              onClick={() =>
                fullscreen
                  ? document.exitFullscreen()
                  : document.documentElement.requestFullscreen()
              }
            >
              {fullscreen ? <Minimize /> : <Maximize />}
            </button>
          )}
        </div>
      </header>
      <section className={styles.pitch}>
        <div className={styles.category}>{copy.category}</div>
        <h1>
          {copy.title} <em>{copy.emphasis}</em>
        </h1>
        <p>{copy.pitch}</p>
        <div className={styles.calls}>
          <PlayLink />
          <Walkthrough />
        </div>
      </section>
      <div className={styles.facts}>
        {facts.map(({ icon: Icon, label }) => (
          <span key={label}>
            <Icon aria-hidden="true" />
            {label}
          </span>
        ))}
      </div>
    </main>
  );
}
