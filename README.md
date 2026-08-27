<div align="center">

![Spicetify](https://img.shields.io/badge/Spicetify-Make%20Spotify%20truly%20yours-1db954?style=for-the-badge&logo=spotify)

![Build](https://img.shields.io/github/actions/workflow/status/spicetify/cli/build.yml?branch=main&label=build&style=flat-square)
![License](https://img.shields.io/github/license/spicetify/cli?style=flat-square)
![Downloads](https://img.shields.io/github/downloads/spicetify/cli/total?style=flat-square)
![Version](https://img.shields.io/github/v/release/spicetify/cli?style=flat-square)

# Make Spotify truly yours.

**Spicetify** to narzędzie CLI do personalizacji Spotify. Umożliwia instalację motywów, rozszerzeń i aplikacji własnych.

</div>

Spicetify to darmowe, open-source'owe narzędzie, które pozwala w pełni dostosować wygląd i działanie aplikacji Spotify na Windows, Linux i macOS. Dzięki niemu możesz:

- Instalować **motywy** (ponad 200 dostępnych w Marketplace).
- Dodawać **rozszerzenia** (np. blokowanie reklam, pełny ekran, historia odtwarzania).
- Instalować **aplikacje własne** (custom apps).
- Modyfikować **CSS i JS** odtwarzacza Spotify.

---

## Spis treści

- [Instalacja](#instalacja)
- [Szybki start](#szybki-start)
- [Komendy](#komendy)
- [Marketplace](#marketplace)
- [Motywowanie](#motywowanie)
- [Rozszerzenia](#rozszerzenia)
- [Contributing](#contributing)
- [Licencja](#licencja)

---

## Instalacja

### Windows (PowerShell)

Otwórz PowerShell i uruchom:

```powershell
iwr -useb https://raw.githubusercontent.com/spicetify/cli/main/install.ps1 | iex
```

### Linux / macOS (Bash)

```bash
curl -fsSL https://raw.githubusercontent.com/spicetify/cli/main/install.sh | sh
```

> Szczegółowe instrukcje znajdziesz w [docs/installation.md](docs/installation.md).

---

## Szybki start

Po instalacji wykonaj pierwszą konfigurację:

```bash
spicetify backup apply
```

To utworzy kopię zapasową oryginalnych plików Spotify i zastosuje domyślne zmiany.

---

## Komendy

| Komenda | Opis |
| --- | --- |
| `spicetify apply` | Stosuje zmiany (motywy, rozszerzenia, CSS/JS) do Spotify. |
| `spicetify backup` | Tworzy kopię zapasową oryginalnych plików Spotify. |
| `spicetify restore` | Przywraca oryginalną, niezmodyfikowaną wersję Spotify. |
| `spicetify list` | Wyświetla zainstalowane motywy i rozszerzenia. |
| `spicetify install <nazwa>` | Pobiera i instaluje motyw/rozszerzenie z Marketplace. |
| `spicetify config` | Przegląda i zmienia konfigurację. |

Pełna dokumentacja komend: [docs/usage.md](docs/usage.md).

---

## Marketplace

Marketplace to katalog z **ponad 200 motywami**, rozszerzeniami i aplikacjami własnymi, dostępny w aplikacji webowej:

> 🌐 [spicetify-marketplace.app](https://spicetify.app)

Marketplace pozwala przeglądać, wyszukiwać i instalować komponenty jednym kliknięciem, a także podglądać zrzuty ekranu każdego motywu.

---

## Motywowanie

Motywy definiowane są plikami `theme.json` (kolory, czcionki, tło) oraz `user.css` (nadpisania CSS). Przykład wyboru motywu `dark`:

```bash
spicetify config current_theme dark
spicetify apply
```

Dowiedz się, jak stworzyć własny motyw: [docs/themes.md](docs/themes.md).

---

## Rozszerzenia

Rozszerzenia to skrypty JavaScript, które dodają nowe funkcje do Spotify. Oficjalne rozszerzenia znajdują się w katalogu [`extensions/`](extensions/):

- **adblock** – blokuje reklamy w Spotify.
- **fullscreen** – dodaje przycisk pełnego ekranu.
- **history** – zapisuje historię odtwarzania.

Jak napisać własne rozszerzenie: [docs/extensions.md](docs/extensions.md).

---

## Contributing

Chętnie przyjmiemy Twój wkład! Zajrzyj do:

- [CONTRIBUTING.md](CONTRIBUTING.md) – jak zgłaszać błędy i proponować zmiany.
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) – zasady współpracy.
- [SECURITY.md](SECURITY.md) – jak zgłaszać luki bezpieczeństwa.

---

## Licencja

Projekt jest wydany na licencji [MIT](LICENSE). Możesz go swobodnie używać, modyfikować i dystrybuować.

---

## Podziękowania

Dziękujemy wszystkim współtwórcom za tworzenie tego projektu! ❤️

*Spicetify nie jest powiązane ani sponsorowane przez Spotify AB. Spotify to znak towarowy Spotify AB.*
