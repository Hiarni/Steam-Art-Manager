<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> **Deutsch** · <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> [English](CHANGELOG.en.md)

# Changelog

## 3.35.0

- **Eigene Steam-Icons in der Sicherung:** Exportieren und Importieren umfassen jetzt auch eigene Icons von Steam-Spielen. Ältere ZIP-Dateien lassen sich weiter importieren.
- **Steam-Konto bleibt gewählt:** Das in den Einstellungen gewählte Konto gilt auch nach einem Neustart.

## 3.34.1

- **Aufräumen ohne Verluste:** Bilder von Soundtracks, installierten und abgewählten Spielen bleiben. Ist die Spieleliste vielleicht unvollständig, fragt das Programm vorher.
- **Sicherer Import:** Eine beschädigte ZIP-Datei ändert nichts mehr, und du erfährst, wie viele Bilder übersprungen wurden.
- **API-Schlüssel bleiben:** Wer die Einstellungen schon während des Ladens öffnete und speicherte, konnte seine Schlüssel verlieren. Das ist behoben.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-de-28.svg" alt="28 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Bilder von Soundtracks und installierten Spielen bleiben beim Aufräumen erhalten |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Fehlen in der Spieleliste vielleicht Titel, etwa aus der Steam-Familie, fragt das Programm vor dem Löschen |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Abgewählte Spiele bleiben abgewählt, wenn du einen Filter oder die Voreinstellung umschaltest |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Dateien, die keine Bilder sind, bleiben im Bilder-Ordner liegen |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Bei doppelten Bildern siehst du immer den jetzigen Stand, und während des Löschens ist „Beide behalten“ gesperrt |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Eine beschädigte ZIP-Datei oder leere Bilder darin ersetzen keine vorhandenen Bilder mehr |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Übersprungene Bilder werden nach dem Import gemeldet, neue Nicht-Steam-Spiele ohne Neustart erkannt |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Importierte WebP-Bilder werden so benannt, dass Steam sie anzeigt |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Vor dem Exportieren fragt das Programm nach ungespeicherten Änderungen |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Während der Dateiauswahl für Import und Export ist das Hauptfenster gesperrt |
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Ein zweites Bild derselben Art bleibt nicht mehr liegen und taucht nach dem Neustart nicht wieder auf |
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Eigene Bilder mit der Endung `.WEBP` in Großbuchstaben zeigt Steam jetzt an |
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Scheitert ein Teil beim Speichern, fehlt die automatische Logo-Position beim nächsten Versuch nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Die Einstellungen öffnen erst, wenn sie geladen sind; vorher konnten dabei die API-Schlüssel verloren gehen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Können die Einstellungen nicht gespeichert werden, versucht das Programm es mehrmals und sagt es dir sonst |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Ein Pfad zu einer Datei wie `steam.exe` beendet das Programm nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Ein neuer Steam-Pfad gilt erst nach dem Neustart, wenn du das Neuladen ablehnst |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Sprache und automatische Logo-Position gehen nicht mehr verloren, wenn dabei ein Neustart ansteht |
| <picture><img src="https://img.shields.io/badge/Spiele-3B82F6?style=flat-square" alt="Spiele"></picture> | Ein Kontowechsel während des Ladens vermischt keine Daten zweier Konten mehr |
| <picture><img src="https://img.shields.io/badge/Spiele-3B82F6?style=flat-square" alt="Spiele"></picture> | Von Hand hinzugefügte Spiele gehen durch einen Kontowechsel nicht mehr verloren |
| <picture><img src="https://img.shields.io/badge/Spiele-3B82F6?style=flat-square" alt="Spiele"></picture> | „Online gehen“ lädt die vollständige Spieleliste nach |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Während die Spiele laden, sagt das Programm das, statt gewählte Bilder wieder zu verlieren |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Ein geändertes Bild wird nach dem Speichern sofort neu angezeigt |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Heruntergeladene Bilder werden beim Start gelöscht, statt sich anzusammeln; gemerkte Bilder werden wirklich wiederverwendet |
| <picture><img src="https://img.shields.io/badge/Werkzeuge-F59E0B?style=flat-square" alt="Werkzeuge"></picture> | Abbrechen beim letzten Bild von „Auf einmal setzen“ wirkt jetzt |
| <picture><img src="https://img.shields.io/badge/Start-E5A00D?style=flat-square" alt="Start"></picture> | Eine beschädigte `libraryfolders.vdf` von Steam beendet das Programm nicht mehr |
| <picture><img src="https://img.shields.io/badge/Ansicht-EC4899?style=flat-square" alt="Ansicht"></picture> | Plattform-Auswahl, Dateitypen und „Keins“ sind jetzt auch deutsch, das Datum im Update-Fenster folgt der Sprache |
| <picture><img src="https://img.shields.io/badge/Dialoge-D946EF?style=flat-square" alt="Dialoge"></picture> | Mehrfaches Klicken auf das Fensterkreuz fragt nur noch einmal |

</details>

## 3.34.0

- **Deutsche Oberfläche:** Das Programm gibt es jetzt auf Deutsch und Englisch. Es richtet sich nach der Sprache deines Systems, in den Einstellungen kannst du sie unter „Sprache“ umstellen, ohne Neustart.
- **Update-Fenster auf Deutsch:** Die Änderungen einer neuen Version erscheinen in der Sprache des Programms.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-de-1.svg" alt="1 Fehlerbehebung – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Dialoge-D946EF?style=flat-square" alt="Dialoge"></picture> | In den Spielelisten von „Auf einmal setzen“, „Startmenü-Icons erneuern“ und „Manuelle Spiele verwalten“ stehen die Überschriften wieder über ihren Spalten |

</details>

## 3.33.0

- **Update-Funktion:** Beim Start sucht das Programm nach einer neuen Version, zeigt die Änderungen und installiert sie nach deiner Zustimmung. Angenommen werden nur signierte Dateien.
- **Sicher speichern:** Beim Speichern, Aufräumen, Importieren und Exportieren gehen keine Bilder und keine Nicht-Steam-Spiele mehr verloren. Wer 3.32.0 nutzt, sollte deshalb aktualisieren, einmalig von Hand.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-de-32.svg" alt="32 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Speichern, Aufräumen, Import und Export verlieren keine Bilder und keine Nicht-Steam-Spiele mehr; `shortcuts.vdf` wird vorher gesichert |
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Das ursprüngliche Symbol eines Steam-Spiels wird gesichert und lässt sich zurückholen |
| <picture><img src="https://img.shields.io/badge/Speichern-EF4444?style=flat-square" alt="Speichern"></picture> | Scheitert ein einzelnes Bild, bleiben die übrigen gespeichert; Änderungen während des Speicherns gehen nicht verloren |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Das Fenster „Current Grids“ löst keine Endlosschleife mehr aus und zeigt Änderungen sofort |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Fehlerseiten und abgebrochene Downloads werden nicht mehr als Bild gespeichert |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Geänderte Symbole lassen sich auch nach einem Neustart zurücksetzen |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Gesperrte alte Dateien, Importe und in Steam gesetzte Symbole führen nicht mehr zu falschen Bildern |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Ausgewählte Dateien bleiben bei Fehlern liegen, Clear Art entfernt auch lose Symbole, die Spieleliste bleibt nach Ladefehlern erhalten |
| <picture><img src="https://img.shields.io/badge/Bilder-8B5CF6?style=flat-square" alt="Bilder"></picture> | Current Grids zeigt nach Clear Art kein kaputtes Bild mehr |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Ein ZIP kann keine Dateien außerhalb des Bilder-Ordners mehr schreiben, ein kaputter Export wird gemeldet |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Eine gute Sicherung wird nie durch eine leere ersetzt, übersprungene Bilder werden gemeldet |
| <picture><img src="https://img.shields.io/badge/Sicherung-10B981?style=flat-square" alt="Sicherung"></picture> | Importierte Bilder ersetzen alte mit anderer Dateiendung |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Die Zählung der Konflikte beim Aufräumen beginnt bei 1 statt bei 2 |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | „Clean“ löscht keine Bilder anderer Steam-Konten mehr und fragt nach, wenn die Spieleliste unvollständig ist |
| <picture><img src="https://img.shields.io/badge/Aufr%C3%A4umen-14B8A6?style=flat-square" alt="Aufräumen"></picture> | Das Fenster für doppelte Bilder zeigt beide in passender Größe nebeneinander |
| <picture><img src="https://img.shields.io/badge/Spiele-3B82F6?style=flat-square" alt="Spiele"></picture> | Laden bleibt bei Fehlern nicht mehr hängen, Wechsel des Steam-Kontos lädt alles neu |
| <picture><img src="https://img.shields.io/badge/Spiele-3B82F6?style=flat-square" alt="Spiele"></picture> | Manuelle Spiele: Added erscheint nur, wenn das Spiel wirklich dazukam, und die Anzeige für eigene Bilder stimmt |
| <picture><img src="https://img.shields.io/badge/Suche-0EA5E9?style=flat-square" alt="Suche"></picture> | SteamGridDB findet das richtige Spiel über die Steam-ID |
| <picture><img src="https://img.shields.io/badge/Suche-0EA5E9?style=flat-square" alt="Suche"></picture> | Der Suchtext verschwindet beim Wechsel des Filters, Strg+F stört Auswahlfelder nicht mehr |
| <picture><img src="https://img.shields.io/badge/Ansicht-EC4899?style=flat-square" alt="Ansicht"></picture> | Die Seitenanzeige unter den Bildern zählt nicht mehr um eins zu hoch und zeigt ohne Treffer 0 |
| <picture><img src="https://img.shields.io/badge/Ansicht-EC4899?style=flat-square" alt="Ansicht"></picture> | Listen bleiben nach Suche oder Größenwechsel nicht mehr leer, keine Bilder des vorigen Spiels mehr, „Missing Grids Only“ stürzt nicht mehr ab |
| <picture><img src="https://img.shields.io/badge/Ansicht-EC4899?style=flat-square" alt="Ansicht"></picture> | Spielnamen mit spitzen Klammern stehen vollständig im Tooltip |
| <picture><img src="https://img.shields.io/badge/Dialoge-D946EF?style=flat-square" alt="Dialoge"></picture> | Rückfragen erscheinen nacheinander und lassen sich nicht mehr mit Esc wegdrücken |
| <picture><img src="https://img.shields.io/badge/Dialoge-D946EF?style=flat-square" alt="Dialoge"></picture> | Manuelle Spiele lassen sich speichern, Originalbilder landen bei der richtigen Bildart, Stapelverarbeitung lässt sich abbrechen |
| <picture><img src="https://img.shields.io/badge/Werkzeuge-F59E0B?style=flat-square" alt="Werkzeuge"></picture> | Startmenü-Symbole: große Bilder werden verkleinert, das alte Symbol bleibt bei Fehlern erhalten |
| <picture><img src="https://img.shields.io/badge/Werkzeuge-F59E0B?style=flat-square" alt="Werkzeuge"></picture> | Batch Apply startet nur mit Internet und Schlüssel, Missing findet auch Spiele nach Clear Art |
| <picture><img src="https://img.shields.io/badge/Start-E5A00D?style=flat-square" alt="Start"></picture> | Ohne Internet friert das Programm beim Start nicht mehr ein, sondern fragt, ob es offline weitergehen soll |
| <picture><img src="https://img.shields.io/badge/Start-E5A00D?style=flat-square" alt="Start"></picture> | Besondere Profilnamen, Konten ohne Spiele und fremde Programme auf Port 8080 beenden die App nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Eigene Spielnamen, gemerkte Bilder und die Listenansicht bleiben nach dem Neustart erhalten |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Eine beschädigte Einstellungsdatei verhindert den Start nicht mehr, API-Schlüssel stehen nicht mehr im Protokoll |
| <picture><img src="https://img.shields.io/badge/Einstellungen-64748B?style=flat-square" alt="Einstellungen"></picture> | Eine gesperrte Datei setzt die Einstellungen nicht mehr zurück, API-Schlüssel landen beim gewählten Konto, der Protokollordner öffnet sich |
| <picture><img src="https://img.shields.io/badge/Sicherheit-2EA44F?style=flat-square" alt="Sicherheit"></picture> | Bildnotizen fremder Nutzer werden nur noch als Text gezeigt |

</details>

## 3.32.0

- Erste eigene Version dieses Repos, auf Grundlage von Steam Art Manager 3.32.0
- Die Update-Suche des Originals ist entfernt, das Programm lädt keine Updates mehr von dort

Ältere Versionen: [Changelog des Originals](CHANGELOG-ORIGINAL.md) (Englisch)
