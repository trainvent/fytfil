# Fytfil

## Spielidee

Fytfil ist ein rundenbasiertes Strategiespiel über die Ausbreitung von Veganismus. Die ursprüngliche Idee einer sozialen Plattform wurde verworfen. Die Weltkarte macht sichtbar, wie eine lokale Kampagne über verbundene Städte andere Kontinente erreicht.

## Fytfil unterstützen

Der Prototyp ist kostenlos spielbar. Die [Unterstützungsseite](https://fytfil.com/donate) verlinkt [Leon auf GitHub Sponsors](https://github.com/sponsors/leonmarq) und den [Kontakt für Organisationen](mailto:finance@trainvent.com?subject=Fytfil%20unterst%C3%BCtzen). Der Quellcode steht unter der [MIT-Lizenz](LICENSE).

## Eine Partie in 30 Jahreszügen

„Prototyp spielen“ öffnet unter `/prototyp` den Bevy-Globus. Fehlt WebGL 2 oder schlägt der Spielstart fehl, öffnet sich die flache Karte unter `/weltkarte`. Während der Globus lädt, kannst du auch selbst dorthin wechseln.

In einer von zehn Städten leben anfangs 5 % der Menschen vegan. Pro Jahr wählst du eine Aktion in einer erreichten Stadt. Sobald im Schnitt 60 % vegan leben, gewinnst du. Jede Stadt zählt gleich viel. Verfehlst du das Ziel auch im 30. Jahr, endet die Partie mit einer Niederlage. Beim Neuladen geht der Spielstand verloren.

| Aktion | Wirkung in Prozentpunkten |
| --- | --- |
| Streetfood | Sofort +11 vor Ort |
| Vegane Mensa | Ab der Eröffnung jährlich +1 vor Ort, einmal pro Stadt |
| Städtetour | Ab 10 % vor Ort sofort +3 in jeder direkt verbundenen Stadt |

Hat nach der Aktion mindestens eine Nachbarstadt 20 % erreicht, kommt pro Jahr ein Punkt dazu. Wer dadurch die Schwelle überschreitet, verbreitet die Bewegung ab dem nächsten Jahr weiter.

Auf dem Globus hat jede Stadt eine Stärke. Alle fünf Jahre gibt es einen zusätzlichen Aktionsbonus. Eine Mensa behält ihre Boni aus dem Eröffnungsjahr. Die flache Karte beschränkt sich auf die drei Grundaktionen, dort gibt jede Mensa jährlich zwei Punkte.

## Initiativen und Landschaft auf dem Globus

In jeder erreichten Stadt öffnet „Initiativen“ (I oder 4) vier weitere Aktionen. Die Auswahl per Klick oder mit 1 bis 4 kostet jeweils ein Jahr. Escape schließt das Menü ohne Zeitverlust.

| Initiative | Wirkung im Spiel |
| --- | --- |
| Lauter Lauch | Die Demo bringt 8 Punkte vor Ort und einen in jeder Nachbarstadt. Jede Stadt kann einmal demonstrieren. |
| Rübenrebellion | Ab vier erreichten Städten bringt ein weltweiter Protest einmal pro Partie 3 Punkte in jeder erreichten Stadt. |
| Aufklärungskongress | Die Gastgeberstadt gewinnt sofort 5 Punkte. Ab dem Eröffnungsjahr gewinnt jede Nachbarstadt drei Jahre lang jährlich einen Punkt. |
| Seitan Forest | Jede Ortsgruppe pflanzt ab der Gründung jährlich 12.000 Bäume. Die vegane Küche bringt jährlich einen Punkt. Die Umgebung ergrünt und die Pflanzungen fördern die weltweite Erholung. |

Unter „Erde“ siehst du die Zahl der Bäume, die alle Ortsgruppen zusammen gepflanzt haben. Der Globus beginnt mit der heutigen Landschaft. Wächst die Bewegung zu langsam, trocknen Böden aus und das Polareis schwindet. Wo viele Menschen vegan leben, erholt sich die Vegetation früher. Dieser Wandel vollzieht sich über mehrere Jahre. Am Ende zeigt ein Zeitsprung die Welt eine Generation später. Die Gruppen, Zukunftsbilder und Spielwerte sind erfunden.

Mit „Erde“ oder E blendest du das Städtenetz aus. Wähle Sahara oder Arktis und nutze „Vorher“ oder die Leertaste für den direkten Vergleich. Mit „Zurück“ oder Escape geht die laufende Partie ohne Zeitverlust weiter.

Ziehe zum Drehen, zoome mit dem Mausrad oder zwei Fingern und wähle Städte direkt auf dem Globus aus. Mit den Pfeiltasten wechselst du auch auf die Rückseite. Die Leertaste zentriert die ausgewählte Stadt. Eingabe startet die Partie, 1 bis 3 wählen Aktionen, H öffnet die Hilfe und R fragt vor dem Neustart nach.

## Website lokal starten

Mit Node.js 24, npm und aktuellem stabilem Rust im Projektordner ausführen. Die Version der `wasm-bindgen-cli` muss zu `wasm-bindgen` in `game/Cargo.lock` passen.

```sh
npm ci
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --root game/target/tools --bin wasm-bindgen
npm run dev
```

[Startseite öffnen](http://localhost:3000) · [3D-Globus](http://localhost:3000/prototyp) · [Flache Karte](http://localhost:3000/weltkarte)

- `npm run dev` und `npm run build` bauen den Globus vor dem Start von Next.js. Nach Änderungen am Rust-Code aktualisiert `npm run game:web` die Dateien unter `public/spiel/`. Mit `WASM_BINDGEN` lässt sich ein anderer Pfad zum Werkzeug angeben.
- `npm run lint` prüft den Code.
- `npm test` baut die statische Version und testet Spielregeln, Start, Ausweichkarte und Bedienung mit Playwright in lokal installiertem Google Chrome.
- `npm run build` erzeugt die Website in `out/`. Mit `npm start` läuft diese Version auf Port 3000.

## Bevy ohne Website

Für das Desktopspiel mit den [Systempaketen für Bevy](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md) im Verzeichnis `game/` ausführen.

```sh
cargo run --locked
cargo test --locked
```

Die Regeln stehen in `game/src/campaign.rs`, die Ansicht in `globe.rs` und `hud.rs`, die Steuerung in `input.rs`. Für den eigenständigen Browser-Prototyp erzeugt `./build-web.sh` im Verzeichnis `game/` die Dateien in `target/site/`. Mit `../node_modules/.bin/sirv target/site --host 127.0.0.1 --port 3218 --dev` lässt sich der [Globus lokal öffnen](http://127.0.0.1:3218/).

## Karte

Die flache Ansicht lädt die fertige Karte aus `public/world.webp`. Die Küsten und Grenzen stammen von [Natural Earth über world-atlas](https://github.com/topojson/world-atlas). Das Relief nutzt [Mapzen Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) mit [Quellenangaben von Tilezen](https://github.com/tilezen/joerd/blob/master/docs/attribution.md), darunter GMTED2010 und ETOPO1. Die Vegetationsfarben, Straßennetze, Wahrzeichen und Spielrouten sind stilisiert.

Bei Änderungen an der Grundkarte erzeugt `npm run map` die Website-Karte und `node scripts/draw-world.mjs --globe` die Kugeltextur `globe.webp` sowie die Maske für Land, Gelände und Eis `habitat.webp` in `game/assets/`. Beim ersten Lauf lädt das Skript die Höhendaten in `build/elevation/`. Spielregeln und Routen der flachen Karte stehen in `app/game.ts`.

Das Bevy-Spiel verwendet [Barlow und Barlow Condensed](https://github.com/jpt/barlow) unter der [SIL Open Font License](game/assets/OFL.txt).

Website mit Erdgrafik, Spielanleitung und Unterstützungsseite, Kartenerzeugung, beide Spielvarianten mit Jahreszügen, Bevy-Globus samt Initiativen und Landschaftswandel, Web-Build, Tests, Lizenzangaben und README wurden mit KI-Unterstützung von OpenAI erstellt oder wesentlich überarbeitet.
