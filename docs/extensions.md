# Rozszerzenia

Rozszerzenia (extensions) to skrypty JavaScript, które dodają nowe funkcje do Spotify. Mogą korzystać z API udostępnianego przez Spicetify (patrz [api.md](api.md)).

## Struktura rozszerzenia

Każde rozszerzenie to katalog z plikiem `manifest.json` i co najmniej jednym skryptem JS:

```
extensions/
└── nazwa-rozszerzenia/
    ├── manifest.json
    └── script.js
```

## Format `manifest.json`

Manifest opisuje rozszerzenie: nazwę, wersję, opis i listę skryptów.

```json
{
  "name": "myextension",
  "version": "1.0.0",
  "description": "Opis mojego rozszerzenia",
  "authors": ["Twoje Imię"],
  "tags": ["utility", "playback"],
  "main": "script.js",
  "scripts": ["script.js", "extra.js"]
}
```

| Klucz | Typ | Opis |
| --- | --- | --- |
| `name` | string | Nazwa rozszerzenia (bez spacji). |
| `version` | string | Wersja semantyczna. |
| `description` | string | Krótki opis. |
| `authors` | array | Autorzy. |
| `tags` | array | Kategorie pomocnicze. |
| `main` | string | Główny plik skryptu. |
| `scripts` | array | Dodatkowe skrypty ładowane kolejno. |

## Jak napisać własne rozszerzenie w JavaScript

Rozszerzenia działają w kontekście przeglądarki Spotify i mają dostęp do globalnego obiektu `Spicetify`.

### Przykład — przywitanie

```js
// script.js
(function () {
  function init() {
    if (typeof Spicetify === 'undefined' || !Spicetify.Player) {
      setTimeout(init, 500);
      return;
    }

    console.log('Moje rozszerzenie działa!');
    Spicetify.Player.addEventListener('songchange', () => {
      const track = Spicetify.Player.data.track;
      console.log('Teraz gra:', track?.name);
    });
  }

  init();
})();
```

### Wskazówki

- Zawsze poczekaj, aż `Spicetify` będzie dostępne (pętla z `setTimeout`).
- Otaczaj kod IIFE, aby nie zaśmiecać globalnej przestrzeni nazw.
- Używaj `Spicetify.Player`, `Spicetify.URI`, `Spicetify.CosmosAsync` (patrz [api.md](api.md)).
- Testuj rozszerzenie, uruchamiając `spicetify apply` i restartując Spotify.

### Przykład — dodanie przycisku

```js
(function () {
  const btn = document.createElement('button');
  btn.textContent = 'Mój przycisk';
  btn.onclick = () => alert('Kliknięto!');
  document.body.appendChild(btn);
})();
```

## Instalacja własnego rozszerzenia

1. Umieść pliki w `~/.spicetify/extensions/<nazwa>/`.
2. Włącz je w konfiguracji:

   ```bash
   spicetify config myextension true
   ```

   (lub dodaj nazwę do listy rozszerzeń w config.toml).

3. Zastosuj i zrestartuj:

   ```bash
   spicetify apply
   ```

## Publikacja rozszerzenia

Aby udostępnić rozszerzenie społeczności, dodaj je do [spicetify/extensions](https://github.com/spicetify/extensions) i otwórz pull request.