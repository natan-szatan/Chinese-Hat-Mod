# Contributing to Spicetify

Dziękujemy za zainteresowanie udziałem w projekcie Spicetify! Twoja pomoc jest bardzo ceniona. Poniżej znajdziesz zasady współpracy, dzięki którym proces będzie płynny i przyjemny dla wszystkich.

## Spis treści

- [Kodeks postępowania](#kodeks-postępowania)
- [Jak zgłosić błąd](#jak-zgłosić-błąd)
- [Jak zaproponować zmianę](#jak-zaproponować-zmianę)
- [Środowisko deweloperskie](#środowisko-deweloperskie)
- [Styl kodu](#styl-kodu)
- [Proces pull requestów](#proces-pull-requestów)

## Kodeks postępowania

Projekt kieruje się [Kodeksem postępowania](CODE_OF_CONDUCT.md). Biorąc udział w projekcie, zobowiązujesz się do jego przestrzegania.

## Jak zgłosić błąd

1. Sprawdź, czy błąd nie został już zgłoszony w [Issues](https://github.com/spicetify/cli/issues).
2. Otwórz nowe zgłoszenie, korzystając z szablonu **Bug Report** w `.github/ISSUE_TEMPLATE/`.
3. Podaj jak najwięcej szczegółów:
   - Wersję Spicetify (`spicetify --version`).
   - System operacyjny i wersję Spotify.
   - Kroki do odtworzenia błędu.
   - Oczekiwane i faktyczne zachowanie.
   - Logi lub zrzuty ekranu.

## Jak zaproponować zmianę

1. Otwórz **Feature Request**, opisując proponowaną funkcję i jej zastosowanie.
2. Poczekaj na dyskusję i akceptację, zanim zaczniesz kodować większe zmiany.
3. Dla małych poprawek możesz od razu przygotować pull request.

## Środowisko deweloperskie

### Wymagania

- [Rust](https://rustup.rs/) (dla CLI) — wersja `1.70+`.
- [Node.js](https://nodejs.org/) `18+` i npm (dla Marketplace).
- Git.

### Klonowanie i budowa CLI

```bash
git clone https://github.com/spicetify/cli.git
cd cli
cargo build --release
```

### Budowa Marketplace

```bash
cd marketplace
npm install
npm run build
```

### Uruchomienie testów

```bash
# Testy CLI
cargo test

# Testy Marketplace
cd marketplace
npm test
```

## Styl kodu

- **Rust**: formatuj kod za pomocą `rustfmt` (`cargo fmt`) i sprawdzaj linterem `clippy` (`cargo clippy`).
- **JavaScript/React**: formatuj kod za pomocą [Prettier](https://prettier.io/).
- Pisz czytelne, samodokumentujące się nazwy zmiennych i funkcji.
- Komentarze dodawaj tylko wtedy, gdy wyjaśniają nieoczywistą logikę.

## Proces pull requestów

1. Utwórz fork repozytorium i gałąź `feature/opis-zmiany`.
2. Wprowadź zmiany, trzymając się stylu kodu.
3. Dodaj/aktualizuj testy dla zmienionego kodu.
4. Upewnij się, że wszystkie testy przechodzą (`cargo test`, `npm test`).
5. Otwórz pull request do gałęzi `main`, opisując wprowadzone zmiany.
6. Poczekaj na recenzję i popraw ewentualne uwagi.

Dziękujemy za Twój wkład! 🚀
