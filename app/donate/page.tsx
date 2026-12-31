import type { Metadata } from "next";
import Link from "next/link";
import {
  ArrowLeft,
  ArrowUpRight,
  CodeXml,
  Heart,
  Landmark,
  Mail,
} from "lucide-react";
import Brand from "../components/brand";
import Planet from "../components/planet";
import poster from "../poster.module.css";
import styles from "./support.module.css";

const links = {
  home: "/",
  sponsors: "https://github.com/sponsors/leonmarq",
  contact: "mailto:finance@trainvent.com?subject=Fytfil%20unterst%C3%BCtzen",
  source: "https://github.com/trainvent/fytfil",
};
const copy = {
  back: "Zurück zur Startseite",
  title: "Fytfil",
  emphasis: "unterstützen",
  intro:
    "Fytfil ist Open Source und kostenlos spielbar. Mit deiner Unterstützung kann ich mehr Zeit in neue Szenarien und eine lebendigere Spielwelt stecken.",
  developer: "Entwicklung",
  personal:
    "Ich bin Leon (@leonmarq) und entwickle Fytfil. Über GitHub Sponsors kannst du mich direkt unterstützen.",
  sponsors: "GitHub Sponsors",
  organizations: "Organisationen",
  partnership:
    "Ihr möchtet Fytfil als Verein, Stiftung oder Unternehmen fördern? Schreibt mir, wie ihr euch eine Zusammenarbeit vorstellt.",
  contact: "Kontakt aufnehmen",
  source: "Quellcode auf GitHub",
};
export const metadata: Metadata = {
  title: `${copy.title} ${copy.emphasis}`,
  description: copy.intro,
  alternates: { canonical: "/donate" },
};

export default function Support() {
  return (
    <main className={`${poster.poster} ${styles.page}`} data-paused="true">
      <div className={styles.world}>
        <Planet />
      </div>
      <header className={poster.masthead}>
        <Brand />
        <Link className={styles.link} href={links.home}>
          <ArrowLeft aria-hidden="true" />
          {copy.back}
        </Link>
      </header>
      <section className={styles.content}>
        <h1>
          {copy.title} <em>{copy.emphasis}</em>
        </h1>
        <p>{copy.intro}</p>
        <div className={styles.groups}>
          <article>
            <h2>
              <Heart aria-hidden="true" />
              {copy.developer}
            </h2>
            <p>{copy.personal}</p>
            <a
              className={poster.play}
              href={links.sponsors}
              target="_blank"
              rel="noopener noreferrer"
            >
              {copy.sponsors}
              <ArrowUpRight aria-hidden="true" />
            </a>
          </article>
          <article>
            <h2>
              <Landmark aria-hidden="true" />
              {copy.organizations}
            </h2>
            <p>{copy.partnership}</p>
            <a className={poster.guide} href={links.contact}>
              <Mail aria-hidden="true" />
              {copy.contact}
            </a>
          </article>
        </div>
      </section>
      <footer>
        <a
          className={styles.link}
          href={links.source}
          target="_blank"
          rel="noopener noreferrer"
        >
          <CodeXml aria-hidden="true" />
          {copy.source}
        </a>
      </footer>
    </main>
  );
}
