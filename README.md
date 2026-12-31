<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="README.en.md">English</a>

<img src="src-tauri/icons/icon.png" width="112" alt="Steam Art Manager">

# Steam Art Manager

**Eigene Bilder für deine Steam-Bibliothek: Cover, Banner, Hintergründe, Logos und Icons.**

Für Windows und Linux · Bilder von SteamGridDB oder aus eigenen Dateien

![Version](https://img.shields.io/github/v/release/Hiarni/Steam-Art-Manager?label=Version&color=5b6cff)
![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-dea584?logo=rust&logoColor=white)
![Lizenz](https://img.shields.io/badge/Lizenz-GPL--3.0-f5a623)

[**Herunterladen**](../../releases/latest) · [**Alle Versionen**](../../releases) · [**Änderungen**](CHANGELOG.md)

</div>

![Hauptfenster mit Spielen links und Bildern von SteamGridDB rechts](docs/de/hauptfenster.png)

*Alle Bilder zeigen erfundene Spiele.*

## Installation

Die Dateien liegen beim [neuesten Release](../../releases/latest):

| System | Datei |
|:--|:--|
| Windows | `Steam.Art.Manager_…_x64_en-US.msi` ausführen. Rund 290 MB groß, weil WebView2 für die Installation ohne Internet dabei ist. |
| Linux (Debian, Ubuntu) | `Steam.Art.Manager_…_amd64.deb` |
| Linux (andere) | `Steam.Art.Manager_…_amd64.AppImage` ausführbar machen und starten |

Beim Start fragt das Programm bei GitHub nach, ob es eine neue Version gibt, und zeigt in der Sprache des Programms, was sich geändert hat. Nach deiner Zustimmung lädt und installiert es sie; unsignierte oder veränderte Dateien werden abgelehnt. Beim `.deb`-Paket öffnet es nur die Download-Seite. *Überspringen* schließt die Meldung bis zum nächsten Start. Version 3.32.0 hat diese Suche noch nicht, von dort einmal von Hand aktualisieren.

![Fenster mit einer neuen Version und ihren Änderungen](docs/de/update.png)

## Was das Programm kann

- Bilder für Steam-Spiele und Nicht-Steam-Verknüpfungen setzen: Capsule, Wide Capsule, Hero, Logo und Icon
- Passende Bilder von [SteamGridDB](https://www.steamgriddb.com) durchsehen und übernehmen oder eigene Dateien nehmen, auch animierte
- Bilder vorher groß ansehen, bei Hero-Bildern mit dem Ausschnitt, den Steam zeigt
- Logo-Position und Logo-Größe auf dem Hero-Bild festlegen
- Die Originalbilder von Steam ansehen und wieder einsetzen
- Spiele als Kacheln oder Liste zeigen, suchen, filtern, sortieren und ausblenden
- Bilder für viele Spiele auf einmal setzen
- Alle Bilder als ZIP sichern und wieder einspielen
- Verwaiste Bilder aufräumen
- Icons der Steam-Einträge im Startmenü erneuern
- Dunkles oder helles Design, auf Wunsch passend zum System
- Oberfläche auf Deutsch oder Englisch, umschaltbar ohne Neustart

## Benutzung

1. Programm starten und in den Einstellungen den SteamGridDB-Schlüssel eintragen (siehe [Einstellungen](#einstellungen)).
2. Unter *Spiele* ein Spiel wählen, oben zwischen *Steam* und *Nicht-Steam* wechseln.
3. Unter *Bilder* mit *Bildart* die Art wählen und ein Bild anklicken. Die Auswahl gilt erst nach dem Speichern, du kannst also viele Spiele auf einmal bearbeiten.
4. Unten auf *Speichern* klicken. *Abbrechen* verwirft alle Änderungen. Bevor das Programm Nicht-Steam-Verknüpfungen ändert, sichert es deren Datei als `shortcuts.vdf.bak`.

Ohne Internet startet das Programm auf Wunsch offline. *Online gehen* unten verbindet wieder mit SteamGridDB.

### Spiele finden

![Liste der Spiele, sortiert nach Spielzeit, mit offenem Filtermenü](docs/de/filter.png)

- **Ansicht:** als Kacheln oder als Liste, die Bilder klein, mittel oder groß (*Bildgröße*).
- **Suchen:** nach Name oder App-ID. `Strg+F` springt ins Suchfeld.
- **Sortieren:** alphabetisch, nach letztem Start oder nach Spielzeit.
- **Einschränken** (*Spiele einschränken*): nur installierte Spiele, nur Spiele ohne Bild der gewählten Art, ausgeblendete mitzeigen.
- **Ausblenden:** über das Auge auf dem Spiel. Das gilt nur in diesem Programm, nicht in Steam.

Mit *Steam-Client verwenden* kommen dazu:

- **Filter:** Sammlungen, Shop-Kategorien, Shop-Tags, Bewertung, Familienfreigabe und die Einstufung für Steam Deck, Steam Frame, Steam Machine und SteamOS.
- **Sortierung:** Kaufdatum, Erscheinungsdatum und Bewertung.

### Bilder aussuchen

![Vorschau eines Hero-Bildes mit dem Ausschnitt, den Steam zeigt](docs/de/vorschau.png)

- **Filter für SteamGridDB:** Links unter *Optionen* wählst du je Bildart Stil, Maße, Dateiformat, statisch oder animiert und Inhalte wie *Nicht jugendfrei*.
- **Vorschau** (*Bild ansehen*): zeigt das Bild groß, dazu Autor, Stil, Maße und Notizen. Bei Hero-Bildern blendet *Steam-Ausschnitt zeigen* ein, welcher Teil in Steam immer zu sehen ist.
- **Falsches Spiel gefunden:** unter *Spiel* einen anderen Treffer wählen oder mit *Suche anpassen* selbst suchen.

Weitere Funktionen stehen im Menü *Bildoptionen* über den Bildern:

- **Eigenes Bild nehmen:** eine eigene Datei nehmen (JPG, PNG, WebP, ICO, GIF oder WebM).
- **Originalbilder ansehen:** die Originalbilder von Steam (alle außer dem Icon) ansehen und einzeln wieder einsetzen.
- **Logo-Position festlegen:** Breite, Höhe und Platz des Logos auf dem Hero-Bild einstellen.
- **Gewählte Bilder zeigen:** nur Bilder zeigen, die du für dieses Spiel schon einmal gewählt hast. Dafür muss *Gewählte Bilder merken* an sein.

![Logo-Position auf dem Hero-Bild einstellen](docs/de/position.png)

Jedes Spiel hat eigene Knöpfe: *Bilder ansehen* zeigt alle fünf Bilder, die es gerade hat, *Bilder entfernen* entfernt alle eigenen Bilder des Spiels und *Änderungen verwerfen* verwirft nur die Änderungen an diesem Spiel.

![Alle aktuellen Bilder eines Spiels](docs/de/bilder.png)

### Werkzeuge

![Fenster Werkzeuge mit sechs Werkzeugen](docs/de/werkzeuge.png)

Die Knöpfe zeigen nur Symbole, der Name erscheint beim Darüberfahren. In dieser Reihenfolge:

- **Exportieren / Importieren:** alle Bilder in eine ZIP-Datei sichern oder aus ihr wiederherstellen. Nach dem Importieren erfährst du, ob Bilder übersprungen wurden. Auch eigene Icons von Steam-Spielen sind dabei; ältere ZIP-Dateien lassen sich weiter importieren.
- **Auf einmal setzen:** für alle ausgewählten Spiele das erste passende Bild von SteamGridDB setzen, für die gewählte Bildart oder mit *Alle Bildarten* für alle fünf. Braucht Internet und den SteamGridDB-Schlüssel.
- **Manuelle Spiele verwalten:** Steam-Spiele hinzufügen, die das Programm nicht von selbst findet, per Suche oder von Hand. Sie werden bei jedem Start mitgeladen.
- **Bilder aufräumen:** Bilder entfernen, die zu keinem Spiel mehr gehören, etwa von Demos oder gelöschten Verknüpfungen. Mit *Individuell* wählst du die Spiele selbst. Vor dem Löschen fragt das Programm, falls deine Spieleliste unvollständig sein könnte.
- **Startmenü-Icons erneuern:** die Icons vorhandener Steam-Einträge im Startmenü an deine geänderten Icons anpassen.

![Capsules auf einmal setzen, mit Auswahl der Spiele](docs/de/stapel.png)

Findet *Bilder aufräumen* zwei Bilder für dasselbe Spiel und dieselbe Bildart, zeigt es beide und fragt, welches bleiben soll.

![Zwei Bilder für dasselbe Spiel, eines davon behalten](docs/de/aufraeumen.png)

### Einstellungen

![Fenster Einstellungen](docs/de/einstellungen.png)

| Einstellung | Wofür |
|:--|:--|
| **Steam-Ordner** | Ordner der Steam-Installation. Nach einer Änderung das Programm neu starten. |
| **SteamGrid-API-Schlüssel** | Nötig, um Bilder von SteamGridDB zu sehen. Kostenlos: auf [SteamGridDB](https://www.steamgriddb.com) mit Steam anmelden, unter *Preferences → API* einen Schlüssel erzeugen und hier einfügen. |
| **Steam-API-Schlüssel** | Freiwillig, für große Bibliotheken empfohlen. Lädt die Spiele schneller über die Steam-Web-API und zeigt auch als privat markierte. Schlüssel gibt es auf der [Steam-Schlüsselseite](https://steamcommunity.com/dev/apikey). |
| **Steam-Client verwenden** | Freiwillig und experimentell. Holt die Spiele direkt aus dem laufenden Steam-Client und schaltet weitere Filter und Sortierungen frei. Dafür startet das Programm Steam einmal mit Remote-Debugging neu; vorher alle Spiele beenden. |
| **Angezeigte App-Arten** | Welche Arten von Steam-Einträgen erscheinen: Spiele, Demos, Anwendungen und Betas. |
| **Gewählte Bilder merken** | Merkt sich gewählte Bilder für *Gewählte Bilder zeigen*. *Speicher leeren* leert den Speicher. |
| **Bilder zuerst in der Vorschau** | Ein Klick auf ein Bild öffnet die Vorschau, statt es gleich zu übernehmen. |
| **Sprache** | Deutsch oder Englisch. *System* nimmt die Sprache deines Systems. Gilt sofort nach dem Speichern. |
| **Steam-Konto** | Für welches Steam-Konto auf diesem PC die Bilder gelten. Die Auswahl bleibt nach einem Neustart erhalten. |
| **Logo-Konfiguration automatisch erstellen** | Hilft, wenn Steam eigene Logos nicht anzeigt. |
| **Fehlersuche** | Öffnet die Entwicklerwerkzeuge zur Fehlersuche. |

![Einstellungen mit der Auswahl der Sprache](docs/de/sprache.png)

Der Ordner-Knopf unten öffnet die Protokolle. Schlüssel und Einstellungen bleiben auf deinem PC, unter Windows in `%APPDATA%\dev.tormak.steam-art-manager\settings.json`, unter Linux in `~/.config/dev.tormak.steam-art-manager/settings.json`.

## Selbst bauen

Voraussetzungen: [Rust und die Tauri-2-Abhängigkeiten](https://v2.tauri.app/start/prerequisites/), [Node.js](https://nodejs.org/) und [Bun](https://bun.sh/).

```
bun i
bun tauri dev
```

`bun tauri dev` startet das Programm zum Testen, die Rust-Abhängigkeiten lädt Cargo dabei selbst. Ein Installer entsteht mit

```
bun tauri build
```

unter `src-tauri/target/release/bundle/` (`msi` unter Windows, `deb` und `AppImage` unter Linux).

## Grundlage

Dieses Repo baut auf [Steam Art Manager](https://github.com/Tormak9970/Steam-Art-Manager) 3.32.0 von Travis Lane (Tormak) auf. Es ist eine eigene Weiterentwicklung und nicht das offizielle Projekt. Seit Dezember 2026 wird es hier verändert; Updates kommen nur aus diesem Repo, nicht vom Original. Dessen Changelog bis 3.31.0 steht in [CHANGELOG-ORIGINAL.md](CHANGELOG-ORIGINAL.md).

Steam ist eine Marke der Valve Corporation. Dieses Projekt steht in keiner Verbindung zu Valve, Steam oder SteamGridDB.

Das Original nennt als Hilfen und Vorbilder: [doZenn](https://github.com/doZenn) (Rat rund um SteamGridDB), [Steam ROM Manager](https://github.com/SteamGridDB/steam-rom-manager), [SteamGridDB Decky Plugin](https://github.com/SteamGridDB/decky-steamgriddb), [SGDBoop](https://github.com/SteamGridDB/SGDBoop) und [node-binary-vdf](https://github.com/cbartondock/node-binary-vdf).

## Lizenz

- Das Programm steht wie das Original unter der [GNU GPL 3.0](LICENSE).
- Der VDF-Parser in `crates/new-vdf-parser` steht unter der [GNU LGPL 2.1](crates/new-vdf-parser/LICENSE).
- Das Programm-Icon beruht auf dem Eimer-Icon von Font Awesome ([Font Awesome License](https://fontawesome.com/license)).

Copyright Travis Lane (Tormak), Änderungen seit Dezember 2026 von Hiarni
