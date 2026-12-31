<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="README.en.md">English</a>

# Steam Art Manager

**Eigene Bilder für deine Steam-Bibliothek: Cover, Banner, Hintergründe, Logos und Icons.**

Für Windows und Linux · Bilder von SteamGridDB oder aus eigenen Dateien

![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-dea584?logo=rust&logoColor=white)
![Lizenz](https://img.shields.io/badge/Lizenz-GPL--3.0-f5a623)

[**Herunterladen**](../../releases/latest) · [**Änderungen**](CHANGELOG.md)

</div>

![Hauptfenster mit Spielen links und Bildern von SteamGridDB rechts](docs/hauptfenster.png)

*Alle Bilder zeigen erfundene Spiele.*

## Installation

Die Dateien liegen beim [neuesten Release](../../releases/latest):

| System | Datei |
|:--|:--|
| Windows | `Steam.Art.Manager_…_x64_en-US.msi` ausführen. Rund 290 MB groß, weil WebView2 für die Installation ohne Internet dabei ist. |
| Linux (Debian, Ubuntu) | `Steam.Art.Manager_…_amd64.deb` |
| Linux (andere) | `Steam.Art.Manager_…_amd64.AppImage` ausführbar machen und starten |

Beim Start fragt das Programm bei GitHub nach, ob es eine neue Version gibt, und zeigt, was sich geändert hat. Nach deiner Zustimmung lädt und installiert es sie; unsignierte oder veränderte Dateien werden abgelehnt. Beim `.deb`-Paket öffnet es nur die Download-Seite. *Skip* schließt die Meldung bis zum nächsten Start. Version 3.32.0 hat diese Suche noch nicht, von dort einmal von Hand aktualisieren.

![Fenster mit einer neuen Version und ihren Änderungen](docs/update.png)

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

## Benutzung

1. Programm starten und in den Einstellungen den SteamGridDB-Schlüssel eintragen (siehe [Einstellungen](#einstellungen)).
2. Unter *Games* ein Spiel wählen, oben zwischen *Steam* und *Non Steam* wechseln.
3. Unter *Grids* mit *Type* die Bildart wählen und ein Bild anklicken. Die Auswahl gilt erst nach dem Speichern, du kannst also viele Spiele auf einmal bearbeiten.
4. Unten auf *Save* klicken. *Cancel* verwirft alle Änderungen. Bevor das Programm Nicht-Steam-Verknüpfungen ändert, sichert es deren Datei als `shortcuts.vdf.bak`.

Ohne Internet startet das Programm auf Wunsch offline. *Go Online* unten verbindet wieder mit SteamGridDB.

### Spiele finden

![Liste der Spiele, sortiert nach Spielzeit, mit offenem Filtermenü](docs/filter.png)

- **Ansicht:** als Kacheln oder als Liste, die Bilder klein, mittel oder groß (*Grid Size*).
- **Suchen:** nach Name oder App-ID. `Strg+F` springt ins Suchfeld.
- **Sortieren:** alphabetisch, nach letztem Start oder nach Spielzeit.
- **Einschränken** (*Restrict Games*): nur installierte Spiele, nur Spiele ohne Bild der gewählten Art, ausgeblendete mitzeigen.
- **Ausblenden:** über das Auge auf dem Spiel. Das gilt nur in diesem Programm, nicht in Steam.

Mit *Use Steam Client* kommen dazu:

- **Filter:** Sammlungen, Shop-Kategorien, Shop-Tags, Bewertung, Familienfreigabe und die Einstufung für Steam Deck, Steam Frame, Steam Machine und SteamOS.
- **Sortierung:** Kaufdatum, Erscheinungsdatum und Bewertung.

### Bilder aussuchen

![Vorschau eines Hero-Bildes mit dem Ausschnitt, den Steam zeigt](docs/vorschau.png)

- **Filter für SteamGridDB:** Links unter *Options* wählst du je Bildart Stil, Maße, Dateiformat, statisch oder animiert und Inhalte wie *Adult Content*.
- **Vorschau** (*View Grid*): zeigt das Bild groß, dazu Autor, Stil, Maße und Notizen. Bei Hero-Bildern blendet *Show Steam Cropping* ein, welcher Teil in Steam immer zu sehen ist.
- **Falsches Spiel gefunden:** unter *Browsing* einen anderen Treffer wählen oder mit *Customize Search* selbst suchen.

Weitere Funktionen stehen im Menü *Grid Options* über den Bildern:

- **Upload Local Art:** eine eigene Datei nehmen (JPG, PNG, WebP, ICO, GIF oder WebM).
- **View Original Grids:** die Originalbilder von Steam (alle außer dem Icon) ansehen und einzeln wieder einsetzen.
- **Set Logo Position:** Breite, Höhe und Platz des Logos auf dem Hero-Bild einstellen.
- **Show Selected Grids:** nur Bilder zeigen, die du für dieses Spiel schon einmal gewählt hast. Dafür muss *Cache Selected Grids* an sein.

![Logo-Position auf dem Hero-Bild einstellen](docs/position.png)

Jedes Spiel hat eigene Knöpfe: *Grids* zeigt alle fünf Bilder, die es gerade hat, *Clear Art* entfernt alle eigenen Bilder des Spiels und *Discard Changes* verwirft nur die Änderungen an diesem Spiel.

![Alle aktuellen Bilder eines Spiels](docs/bilder.png)

### Werkzeuge

![Fenster Tools mit sechs Werkzeugen](docs/werkzeuge.png)

Die Knöpfe zeigen nur Symbole, der Name erscheint beim Darüberfahren. In dieser Reihenfolge:

- **Export / Import:** alle Bilder in eine ZIP-Datei sichern oder aus ihr wiederherstellen.
- **Batch Apply:** für alle ausgewählten Spiele das erste passende Bild von SteamGridDB setzen, für die gewählte Bildart oder mit *All Grid Types* für alle fünf. Braucht Internet und den SteamGridDB-Schlüssel.
- **Manage Manual Games:** Steam-Spiele hinzufügen, die das Programm nicht von selbst findet, per Suche oder von Hand. Sie werden bei jedem Start mitgeladen.
- **Clean Grids:** Bilder entfernen, die zu keinem Spiel mehr gehören, etwa von Demos oder gelöschten Verknüpfungen. Mit *Custom* wählst du die Spiele selbst.
- **Update Game Tiles:** die Icons vorhandener Steam-Einträge im Startmenü an deine geänderten Icons anpassen.

![Batch Apply mit Auswahl der Spiele](docs/stapel.png)

Findet *Clean Grids* zwei Bilder für dasselbe Spiel und dieselbe Bildart, zeigt es beide und fragt, welches bleiben soll.

![Zwei Bilder für dasselbe Spiel, eines davon behalten](docs/aufraeumen.png)

### Einstellungen

![Fenster Settings](docs/einstellungen.png)

| Einstellung | Wofür |
|:--|:--|
| **Steam Install Path** | Ordner der Steam-Installation. Nach einer Änderung das Programm neu starten. |
| **SteamGrid Api Key** | Nötig, um Bilder von SteamGridDB zu sehen. Kostenlos: auf [SteamGridDB](https://www.steamgriddb.com) mit Steam anmelden, unter *Preferences → API* einen Schlüssel erzeugen und hier einfügen. |
| **Steam Api key** | Freiwillig, für große Bibliotheken empfohlen. Lädt die Spiele schneller über die Steam-Web-API und zeigt auch als privat markierte. Schlüssel gibt es auf der [Steam-Schlüsselseite](https://steamcommunity.com/dev/apikey). |
| **Use Steam Client** | Freiwillig und experimentell. Holt die Spiele direkt aus dem laufenden Steam-Client und schaltet weitere Filter und Sortierungen frei. Dafür startet das Programm Steam einmal mit Remote-Debugging neu; vorher alle Spiele beenden. |
| **App Types to Display** | Welche Arten von Steam-Einträgen erscheinen: Spiele, Demos, Anwendungen und Betas. |
| **Cache Selected Grids** | Merkt sich gewählte Bilder für *Show Selected Grids*. *Clear Cache* leert den Speicher. |
| **Preview Grids by Default** | Ein Klick auf ein Bild öffnet die Vorschau, statt es gleich zu übernehmen. |
| **Steam User** | Für welches Steam-Konto auf diesem PC die Bilder gelten. |
| **Automatically Generate Logo Config** | Hilft, wenn Steam eigene Logos nicht anzeigt. |
| **Debug Mode** | Öffnet die Entwicklerwerkzeuge zur Fehlersuche. |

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
