import type { Metadata } from "next";
import "@fontsource/barlow-condensed/latin-800.css";
import "@fontsource/barlow-condensed/latin-800-italic.css";
import "@fontsource-variable/inter";
import "./globals.css";

const siteUrl = "https://fytfil.com";

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: "Fytfil – Die vegane Weltkampagne",
  description:
    "Starte in einer Stadt und verbreite Veganismus über Kontinente. Ein rundenbasiertes Strategiespiel auf der Weltkarte.",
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
