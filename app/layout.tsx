import type { Metadata } from "next";
import "@fontsource/barlow-condensed/latin-800.css";
import "@fontsource/barlow-condensed/latin-800-italic.css";
import "@fontsource-variable/inter";
import "./globals.css";

const siteUrl = "https://fytfil.com";
const title = "Fytfil – Mach die Welt vegan";
const description =
  "Starte deine vegane Kampagne in einer von zehn Städten. Probiere den Prototyp des rundenbasierten Strategiespiels direkt im Browser aus.";

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title,
  description,
  openGraph: {
    title,
    description,
    siteName: "Fytfil",
    locale: "de_DE",
    images: [
      { url: "/earth.webp", alt: "Die Erde mit leuchtenden Städten bei Nacht" },
    ],
  },
  alternates: { canonical: siteUrl },
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="de">
      <body>{children}</body>
    </html>
  );
}
