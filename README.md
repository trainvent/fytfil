# Fytfil

## Spielidee

Fytfil ist ein rundenbasiertes Strategiespiel über die Ausbreitung von Veganismus. Die ursprüngliche Idee einer sozialen Plattform wurde verworfen. Die Weltkarte macht sichtbar, wie eine lokale Kampagne über verbundene Städte andere Kontinente erreicht.

## Eine Partie

Wähle eine von zehn Startstädten. Dort leben anfangs 5 % der Menschen vegan. Du hast 18 Monate Zeit, weltweit 60 % zu erreichen. Jede Stadt zählt gleich viel. Die Werte sind für das Spiel erfunden.

Pro Monat wählst du eine Aktion in einer Stadt, in der bereits Menschen vegan leben.

| Aktion | Wirkung in Prozentpunkten |
| --- | --- |
| Streetfood | Sofort +18 vor Ort |
| Vegane Mensa | Ab dem Eröffnungsmonat dauerhaft +3 vor Ort, einmal pro Stadt |
| Städtetour | Ab 10 % vor Ort sofort +6 in jeder direkt verbundenen Stadt |

Nach der Aktion gibt jede Stadt ab 20 % einen Punkt an jede Nachbarstadt weiter. Danach kommt der Zuwachs durch die Mensen dazu. Erreicht eine Stadt erst durch diesen Monatsabschluss 20 %, verbreitet sie die Bewegung ab dem nächsten Monat weiter.

Du kannst die Karte ziehen und mit den Schaltflächen + und − zoomen. Das Fadenkreuz bringt dich zur ausgewählten Stadt zurück. Die Partie läuft im Arbeitsspeicher und endet beim Neuladen.

## Lokal starten

Mit Node.js 24 und npm im Projektordner ausführen.

```sh
npm ci
npm run dev
```

[Startseite öffnen](http://localhost:3000) · [Direkt zum Prototyp](http://localhost:3000/prototyp)

- `npm run lint` prüft den Code.
- `npm test` baut die statische Version und testet Spielregeln und Bedienung mit Playwright in lokal installiertem Google Chrome.
- `npm run build` erzeugt die Website in `out/`. Mit `npm start` läuft diese Version auf Port 3000.

## Karte

Das Spiel lädt die fertige Karte aus `public/world.webp`. Die Küsten und Grenzen stammen von [Natural Earth über world-atlas](https://github.com/topojson/world-atlas). Das Relief nutzt [Mapzen Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) mit [Quellenangaben von Tilezen](https://github.com/tilezen/joerd/blob/master/docs/attribution.md), darunter GMTED2010 und ETOPO1. Die Vegetationsfarben, Straßennetze, Wahrzeichen und Spielrouten sind stilisiert.

Nur für Änderungen an der Grundkarte ist `npm run map` nötig. Beim ersten Lauf lädt das Skript die Höhendaten in `build/elevation/`. Spielregeln und Routen stehen in `app/game.ts`.

Die Startseite mit Erdgrafik, das Spiel, die Karte und ihre Erzeugung, die Tests und dieses README wurden mit KI-Unterstützung von OpenAI erstellt oder wesentlich überarbeitet.
