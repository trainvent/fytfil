# Fytfil

## Spielidee

Fytfil ist ein rundenbasiertes Strategiespiel über die Ausbreitung von Veganismus. Die ursprüngliche Idee einer sozialen Plattform wurde verworfen. Die Weltkarte macht sichtbar, wie eine lokale Kampagne über verbundene Städte andere Kontinente erreicht.

## Bevy-Spiel mit 3D-Globus

Die eigenständige Rust-Version in `game/` läuft als Desktopspiel und im Browser. Die Website unter `/prototyp` behält ihre bisherige Weltkarte. Zum Starten mit einer aktuellen stabilen Rust-Toolchain und den [Systempaketen für Bevy](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md) im Projektordner ausführen.

```sh
cd game
cargo run --locked
```

Wähle eine Startstadt und erreiche in 18 Monaten im Schnitt 60 % über alle zehn Städte. Streetfood bringt sofort 16 Punkte, eine Mensa jeden Monat 3 und eine Tour ab 10 % vor Ort je 5 in den verbundenen Städten. Jede Stadt hat eine Stärke. Alle drei Monate kommt ein zeitlich begrenzter Bonus hinzu. Beide Boni können sich addieren. Ab 20 % breitet sich die Bewegung entlang der grünen Routen von selbst aus. Beim Schließen endet die Partie.

In jeder erreichten Stadt öffnet „Initiativen“ (I oder 4) vier weitere Aktionen. Die Auswahl per Klick oder mit 1 bis 4 kostet jeweils einen Monat. Escape schließt das Menü ohne Zeitverlust.

| Initiative | Wirkung im Spiel |
| --- | --- |
| Lauter Lauch | Die Demo bringt 12 Punkte vor Ort und 2 in jeder Nachbarstadt. Jede Stadt kann einmal demonstrieren. |
| Rübenrebellion | Ab vier erreichten Städten bringt ein weltweiter Protest einmal pro Partie 4 Punkte in jeder erreichten Stadt. |
| Aufklärungskongress | Die Gastgeberstadt gewinnt sofort 8 Punkte. Ab dem Eröffnungsmonat gewinnt jede Nachbarstadt drei Monate lang monatlich 2 Punkte. |
| Seitan Forest | Jede Ortsgruppe pflanzt ab der Gründung monatlich 1.000 Bäume. Die vegane Küche bringt monatlich 2 Punkte. Die Umgebung ergrünt und die Pflanzungen fördern die weltweite Erholung. |

Alle Gruppen sind erfunden. Unter „Erde“ siehst du die Zahl der Bäume, die alle Ortsgruppen zusammen gepflanzt haben.

Der Globus beginnt mit der heutigen Landschaft. Bleibt die Bewegung hinter dem Monatsziel zurück, trocknen Böden aus und das Polareis schwindet. Wo viele Menschen vegan leben, erholt sich die Vegetation früher. Am Ende zeigt ein Zeitsprung die Welt eine Generation später. Diese beiden Zukunftsbilder und die Schwellenwerte sind für das Spiel erfunden.

Mit „Erde“ oder E blendest du das Städtenetz aus. Wähle Sahara oder Arktis und nutze „Vorher“ oder die Leertaste für den direkten Vergleich. Mit „Zurück“ oder Escape geht die laufende Partie ohne Zeitverlust weiter.

Ziehe zum Drehen, zoome mit dem Mausrad oder zwei Fingern und wähle Städte direkt auf dem Globus aus. Mit den Pfeiltasten wechselst du auch auf die Rückseite. Die Leertaste zentriert die ausgewählte Stadt. Eingabe startet die Partie, 1 bis 3 wählen Aktionen, H öffnet die Hilfe und R fragt vor dem Neustart nach.

`cargo test --locked` prüft Kampagnen und Globus. Die Regeln stehen in `game/src/campaign.rs`, die Ansicht in `globe.rs` und `hud.rs`, die Steuerung in `input.rs`. Für die lokale Webversion mit WebGL 2 nach `npm ci` im Projektordner im Verzeichnis `game/` ausführen.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --root target/tools
./build-web.sh
../node_modules/.bin/sirv target/site --host 127.0.0.1 --port 3218 --dev
```

[Lokales Bevy-Spiel öffnen](http://127.0.0.1:3218/). Die Version von `wasm-bindgen-cli` muss zu `wasm-bindgen` in `game/Cargo.lock` passen. Bei vorhandenem Werkzeug reicht der Aufruf ab `./build-web.sh`. Ein anderer Pfad lässt sich mit `WASM_BINDGEN` angeben.

## Eine Partie auf der Website

Wähle eine von zehn Startstädten. Dort leben anfangs 5 % der Menschen vegan. Du hast 18 Monate Zeit, weltweit 60 % zu erreichen. Jede Stadt zählt gleich viel. Die Werte sind für das Spiel erfunden.

Pro Monat wählst du eine Aktion in einer Stadt, in der bereits Menschen vegan leben.

| Aktion | Wirkung in Prozentpunkten |
| --- | --- |
| Streetfood | Sofort +18 vor Ort |
| Vegane Mensa | Ab dem Eröffnungsmonat dauerhaft +3 vor Ort, einmal pro Stadt |
| Städtetour | Ab 10 % vor Ort sofort +6 in jeder direkt verbundenen Stadt |

Nach der Aktion gibt jede Stadt ab 20 % einen Punkt an jede Nachbarstadt weiter. Danach kommt der Zuwachs durch die Mensen dazu. Erreicht eine Stadt erst durch diesen Monatsabschluss 20 %, verbreitet sie die Bewegung ab dem nächsten Monat weiter.

Du kannst die Karte ziehen und mit den Schaltflächen + und − zoomen. Das Fadenkreuz bringt dich zur ausgewählten Stadt zurück. Die Partie läuft im Arbeitsspeicher und endet beim Neuladen.

## Website lokal starten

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

Bei Änderungen an der Grundkarte erzeugt `npm run map` die Website-Karte und `node scripts/draw-world.mjs --globe` die Kugeltextur `globe.webp` sowie die Maske für Land, Gelände und Eis `habitat.webp` in `game/assets/`. Beim ersten Lauf lädt das Skript die Höhendaten in `build/elevation/`. Spielregeln und Routen der Website stehen in `app/game.ts`.

Das Bevy-Spiel verwendet [Barlow und Barlow Condensed](https://github.com/jpt/barlow) unter der [SIL Open Font License](game/assets/OFL.txt).

Die Startseite mit Erdgrafik, das Webspiel, das Bevy-Spiel samt Initiativen, Landschaftswandel und Web-Build, die Kartenerzeugung, Tests und dieses README wurden mit KI-Unterstützung von OpenAI erstellt oder wesentlich überarbeitet.
