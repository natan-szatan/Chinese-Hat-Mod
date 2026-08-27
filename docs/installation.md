# Instalacja

Ten przewodnik przeprowadzi Cię przez instalację Spicetify na Windows, macOS i Linux.

## Wymagania systemowe

| System | Wersja |
| --- | --- |
| Windows | Windows 10+ |
| macOS | macOS 11+ |
| Linux | x64 (Ubuntu, Debian, Fedora, Arch…) |

Dodatkowo musisz mieć zainstalowaną aplikację **Spotify Desktop** (zainstalowaną systemowo, nie wersję webową).

## Instalacja przez skrypt

Najprostszy sposób to użycie oficjalnego skryptu instalacyjnego.

### Windows (PowerShell)

Otwórz **PowerShell** jako administrator i wykonaj:

```powershell
iwr -useb https://raw.githubusercontent.com/spicetify/cli/main/scripts/install.ps1 | iex
```

Skrypt:

1. Sprawdzi uprawnienia administratora.
2. Pobierze najnowszą wersję z **GitHub Releases**.
3. Zainstaluje pliki w `%AppData%\spicetify\`.
4. Doda Spicetify do `PATH`.
5. Wyświetli komunikat: `Spicetify installed successfully!`

### Linux / macOS (Bash)

```bash
curl -fsSL https://raw.githubusercontent.com/spicetify/cli/main/scripts/install.sh | sh
```

Skrypt:

1. Wykryje architekturę systemu.
2. Pobierze najnowsze wydanie przez `curl`.
3. Rozpakuje je przez `tar` do `~/.spicetify/`.
4. Doda katalog do `PATH` (w `.bashrc`, `.zshrc` lub `.profile`).
5. Wyświetli komunikat sukcesu.

## Instalacja ręczna

Jeśli wolisz instalować ręcznie:

1. Pobierz plik wykonywalny dla swojego systemu ze strony **Releases** (`spicetify-linux-x64.tar.gz`, `spicetify-macos.tar.gz` lub `spicetify-windows-x64.zip`).
2. Rozpakuj archiwum.
3. Umieść binarkę `spicetify` w katalogu w `PATH` (np. `/usr/local/bin` na Linux/macOS lub `C:\Program Files\spicetify` na Windows).
4. Dodaj katalog do `PATH`, jeśli jeszcze go tam nie ma.
5. Zweryfikuj instalację:

```bash
spicetify --version
```

## Konfiguracja

Po instalacji skonfiguruj ścieżkę do Spotify:

```bash
spicetify config spotify_path "/path/to/spotify"
```

Typowe ścieżki:

| System | Ścieżka |
| --- | --- |
| Windows | `%APPDATA%\Spotify` |
| macOS | `/Applications/Spotify.app/Contents/Resources` |
| Linux | `/opt/spotify` (lub `~/.local/share/spotify`) |

Następnie wykonaj pierwsze kopię zapasową i aplikację zmian:

```bash
spicetify backup apply
```

Zrestartuj Spotify, aby zobaczyć zmiany.

## Weryfikacja

```bash
spicetify list
```

Powinieneś zobaczyć listę zainstalowanych motywów i rozszerzeń.