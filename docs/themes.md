# Motywy

Motywy definiują wygląd Spotify: kolory, czcionki i tło. Każdy motyw składa się z dwóch plików:

- `theme.json` — definicja kolorów, czcionek i tła.
- `user.css` — nadpisania CSS dla drobnych poprawek.

## Struktura motywu

```
themes/
└── nazwa-motywu/
    ├── theme.json
    └── user.css
```

## Format `theme.json`

`theme.json` to dokument JSON z kluczami `colors`, `font` i `background`.

```json
{
  "name": "mytheme",
  "description": "Mój własny motyw",
  "colors": {
    "main": "#121212",
    "sidebar": "#181818",
    "player": "#1db954",
    "card": "#242424",
    "button": "#1db954",
    "text": "#ffffff",
    "subtext": "#b3b3b3"
  },
  "font": {
    "family": "Circular, Helvetica, Arial, sans-serif",
    "size": "16px"
  },
  "background": {
    "type": "solid",
    "color": "#121212"
  }
}
```

### Klucz `colors`

| Klucz | Opis |
| --- | --- |
| `main` | Główny kolor tła aplikacji. |
| `sidebar` | Kolor panelu bocznego. |
| `player` | Kolor paska odtwarzacza. |
| `card` | Kolor kart utworów/albumów. |
| `button` | Kolor przycisków akcentowych. |
| `text` | Kolor tekstu głównego. |
| `subtext` | Kolor tekstu drugorzędnego. |

### Klucz `font`

Definiuje rodzinę czcionek i rozmiar:

- `family` — lista czcionek (pierwsza dostępna zostanie użyta).
- `size` — bazowy rozmiar tekstu.

### Klucz `background`

Definiuje tło. Może być:

- `{"type": "solid", "color": "#121212"}` — jednolite tło.
- `{"type": "image", "image": "url", "blur": 0}` — tło z obrazka.

## Jak stworzyć własny motyw

1. Utwórz katalog `~/.spicetify/themes/mymotyw/`.
2. Dodaj `theme.json` (patrz wyżej).
3. Dodaj `user.css` z ewentualnymi nadpisaniami:

   ```css
   /* user.css */
   body { background-color: #0d0d0d; }
   .main-actionBar-accentButton { background-color: #ff6347 !important; }
   ```

4. Włącz motyw i zastosuj:

   ```bash
   spicetify config current_theme mymotyw
   spicetify apply
   ```

5. Zrestartuj Spotify.

## Kolorystyki (color schemes)

Możesz zdefiniować wiele schematów kolorów w jednym `theme.json` pod kluczem `schemes` i wybierać je przez `color_scheme`.

## Publikacja motywu

Aby podzielić się motywem, dodaj go do repozytorium [spicetify/themes](https://github.com/spicetify/themes) w katalogu `themes/nazwa/` i otwórz pull request.