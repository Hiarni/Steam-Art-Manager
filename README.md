<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="README.en.md">English</a>

# Steam Art Manager

**Eigene Bilder für deine Steam-Bibliothek: Cover, Banner, Hintergründe, Logos und Icons.**

Für Windows und Linux · Bilder von SteamGridDB oder aus eigenen Dateien

![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-dea584?logo=rust&logoColor=white)
![Lizenz](https://img.shields.io/badge/Lizenz-GPL--3.0-f5a623)

[**Änderungen**](CHANGELOG.md)

</div>

![Hauptfenster von Steam Art Manager](./public/progress-images/v3.20.0/final-ui_v3.20.0.png)

## Was das Programm kann

- Bilder für Steam-Spiele und Nicht-Steam-Verknüpfungen setzen: Capsule, Wide Capsule, Hero, Logo und Icon
- Passende Bilder von [SteamGridDB](https://www.steamgriddb.com) durchsehen und übernehmen oder eigene Dateien hochladen
- Logo-Position auf dem Hero-Bild festlegen
- Spiele filtern und sortieren, mit dem Steam-Client zusätzlich nach Deck-Kompatibilität, Familienfreigabe und mehr
- Alle Bilder als ZIP sichern und wieder einspielen
- Verwaiste Bilder aufräumen
- Kacheln für Startmenü und Desktop-Verknüpfungen erneuern

## Benutzung

1. Programm starten und warten, bis die Spiele geladen sind.
2. Spiel wählen und für jede Bildart ein Bild aussuchen oder mit „Upload Local Art“ eine eigene Datei nehmen. Die Auswahl bleibt bis zum Speichern im Speicher, du kannst also viele Spiele auf einmal bearbeiten.
3. Änderungen speichern.

### Einstellungen

| Einstellung | Wofür |
|:--|:--|
| **SteamGrid Api Key** | Nötig, um Bilder von SteamGridDB zu sehen. Kostenlos: auf [SteamGridDB](https://www.steamgriddb.com) mit Steam anmelden, unter *Preferences → API* einen Schlüssel erzeugen und hier einfügen. |
| **Steam Api key** | Freiwillig. Lädt die Spiele schneller über die Steam-Web-API. Schlüssel gibt es auf der [Steam-Schlüsselseite](https://steamcommunity.com/dev/apikey). |
| **Use Steam Client** | Freiwillig. Holt die Spiele direkt aus dem laufenden Steam-Client und schaltet weitere Filter frei. Dafür startet das Programm Steam einmal mit Remote-Debugging neu; vorher alle Spiele beenden. |

### Werkzeuge

Im Fenster *Tools*:

- **Export / Import:** alle Bilder in eine ZIP-Datei sichern oder aus ihr wiederherstellen.
- **Batch Apply:** Bilder von SteamGridDB für viele Spiele auf einmal setzen.
- **Manage Manual Games:** Steam-Spiele hinzufügen, die das Programm nicht von selbst findet. Sie werden bei jedem Start mitgeladen.
- **Clean Grids:** Bilder entfernen, die zu keinem Spiel mehr gehören. Das passiert, wenn Steam die ID einer Nicht-Steam-Verknüpfung ändert.
- **Update Game Tiles:** Icons für Startmenü und Desktop-Verknüpfungen erneuern.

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

> [!NOTE]
> Die eingebaute Update-Prüfung (`src-tauri/tauri.conf.json`, `plugins.updater`) zeigt noch auf die Versionen des Originals.

## Grundlage

Dieses Repo baut auf [Steam Art Manager](https://github.com/Tormak9970/Steam-Art-Manager) 3.32.0 von Travis Lane (Tormak) auf. Es ist eine eigene Weiterentwicklung und nicht das offizielle Projekt. Der Changelog bis 3.31.0 stammt aus dem Original.

Das Original nennt als Hilfen und Vorbilder: [doZenn](https://github.com/doZenn) (Rat rund um SteamGridDB), [Steam ROM Manager](https://github.com/SteamGridDB/steam-rom-manager), [SteamGridDB Decky Plugin](https://github.com/SteamGridDB/decky-steamgriddb), [SGDBoop](https://github.com/SteamGridDB/SGDBoop) und [node-binary-vdf](https://github.com/cbartondock/node-binary-vdf).

## Lizenz

- Das Programm steht wie das Original unter der [GNU GPL 3.0](LICENSE).
- Der VDF-Parser in `crates/new-vdf-parser` steht unter der [GNU LGPL 2.1](crates/new-vdf-parser/LICENSE).
- Das Programm-Icon beruht auf dem Eimer-Icon von Font Awesome ([Font Awesome License](https://fontawesome.com/license)).

Copyright Travis Lane (Tormak)
