# Użycie

Ten przewodnik opisuje wszystkie komendy Spicetify CLI wraz z przykładami.

## Komendy

### `spicetify backup`

Tworzy kopię zapasową oryginalnych plików Spotify.

```bash
spicetify backup
```

> Zawsze wykonuj `backup` przed pierwszym `apply`, aby móc wrócić do stanu oryginalnego.

### `spicetify restore`

Przywraca oryginalne, niezmodyfikowane pliki Spotify.

```bash
spicetify restore
```

### `spicetify apply`

Stosuje zmiany (motywy, rozszerzenia, CSS/JS) do Spotify.

```bash
spicetify apply
```

Aby jednocześnie utworzyć kopię zapasową:

```bash
spicetify apply --backup
```

Po każdym `apply` zrestartuj Spotify, aby zobaczyć efekt.

### `spicetify list`

Wyświetla zainstalowane motywy i rozszerzenia oraz aktualnie wybrany motyw.

```bash
spicetify list
```

### `spicetify install <nazwa>`

Instaluje motyw lub rozszerzenie z Marketplace.

```bash
spicetify install dark
```

Po instalacji włącz motyw i zastosuj zmiany:

```bash
spicetify config current_theme dark
spicetify apply
```

### `spicetify config`

Przegląda lub zmienia konfigurację.

```bash
# Wyświetl całą konfigurację
spicetify config --show

# Ustaw ścieżkę do Spotify
spicetify config spotify_path "/opt/spotify"

# Zmień motyw
spicetify config current_theme dark

# Zmień kolorystykę motywu
spicetify config color_scheme "scheme-name"
```

## Zmiana motywu po edycji `user.css`

Motywy są plikami `theme.json` + `user.css` w katalogu `~/.spicetify/themes/<nazwa>/`.

1. Edytuj `user.css` wybranego motywu.
2. Upewnij się, że motyw jest aktywny:

   ```bash
   spicetify config current_theme mytheme
   ```

3. Zastosuj zmiany:

   ```bash
   spicetify apply
   ```

4. Zrestartuj Spotify.

## Własne CSS użytkownika

Możesz wskazać dodatkowy plik CSS nakładany po motywie:

```bash
spicetify config custom_css_path "/home/user/custom.css"
spicetify apply
```

## Włączanie/wyłączanie rozszerzeń

Rozszerzenia można włączać i wyłączać przez konfigurację:

```bash
spicetify config adblock true
spicetify config fullscreen true
spicetify config history false
spicetify apply
```

## Pomoc

```bash
spicetify --help
spicetify --version
```