# API Spicetify

Spicetify udostępnia rozszerzeniom globalny obiekt `Spicetify`, który daje dostęp do wewnętrznych funkcji klienta Spotify. Poniżej znajdziesz najważniejsze części API.

## `Spicetify.Player`

Kontroluje i monitoruje odtwarzacz.

### Właściwości

| Właściwość | Typ | Opis |
| --- | --- | --- |
| `data` | object | Bieżące dane (np. `data.track`). |
| `isPlaying` | boolean | Czy odtwarzanie trwa. |
| `isShuffle` | boolean | Czy włączone losowanie. |
| `isRepeating` | boolean | Tryb powtarzania (`0`, `1`, `2`). |

### Metody

| Metoda | Opis |
| --- | --- |
| `play()` | Rozpoczyna odtwarzanie. |
| `pause()` | Pauzuje odtwarzanie. |
| `next()` | Następny utwór. |
| `prev()` | Poprzedni utwór. |
| `seek(seconds)` | Przesuwa do danej sekundy. |
| `addEventListener(event, callback)` | Nasłuchuje zdarzeń odtwarzacza. |
| `removeEventListener(event, callback)` | Usuwa nasłuch. |

### Zdarzenia

| Zdarzenie | Opis |
| --- | --- |
| `songchange` | Zmiana utworu. |
| `play` | Rozpoczęcie odtwarzania. |
| `pause` | Wstrzymanie odtwarzania. |
| `progress` | Postęp odtwarzania. |
| `shufflechange` | Zmiana trybu losowania. |
| `repeatchange` | Zmiana trybu powtarzania. |

```js
Spicetify.Player.addEventListener('songchange', () => {
  console.log('Teraz gra:', Spicetify.Player.data.track?.name);
});
```

## `Spicetify.URI`

Pomaga parsować i tworzyć identyfikatory Spotify (URI).

| Metoda | Opis |
| --- | --- |
| `fromString(uri)` | Parsuje URI do obiektu. |
| `isTrack(uri)` | Czy URI to utwór. |
| `isAlbum(uri)` | Czy URI to album. |
| `isPlaylist(uri)` | Czy URI to playlista. |
| `isAd(uri)` | Czy URI to reklama. |
| `from(id, type)` | Tworzy URI z id i typu. |

```js
const uri = Spicetify.URI.fromString('spotify:track:4cOdK2wGLETKBW3PvgPWqT');
if (Spicetify.URI.isTrack(uri)) {
  console.log('To utwór:', uri.id);
}
```

## `Spicetify.CosmosAsync`

Wykonuje zapytania do wewnętrznego API Spotify (Cosmos).

```js
const result = await Spicetify.CosmosAsync.get('sp://core-profile/v1/profile');
console.log(result);
```

| Metoda | Opis |
| --- | --- |
| `get(url)` | Zapytanie GET. |
| `post(url, body)` | Zapytanie POST. |
| `put(url, body)` | Zapytanie PUT. |
| `del(url)` | Zapytanie DELETE. |

## `Spicetify.Platform`

Dostęp do serwisów platformy (LocalStorage, History, itd.).

```js
const { LocalStorage } = Spicetify.Platform;
LocalStorage.set('mój-klucz', 'wartość');
console.log(LocalStorage.get('mój-klucz'));
```

## `Spicetify.CSS` (sekcja `Spicetify.CSS`)

Narzędzia do manipulacji stylami i dołączania arkuszy CSS.

| Metoda | Opis |
| --- | --- |
| `injectCSS(css)` | Wstrzykuje podany CSS do dokumentu. |
| `getVariable(name)` | Pobiera wartość zmiennej CSS. |
| `setVariable(name, value)` | Ustawia zmienną CSS. |

```js
Spicetify.CSS.injectCSS('.moja-klasa { color: red; }');
```

## `Spicetify.Menu`

Tworzy pozycje menu kontekstowego.

| Metoda | Opis |
| --- | --- |
| `Item(label, onClick, options)` | Tworzy pozycję menu. |
| `SubMenu(label, children, options)` | Tworzy podmenu. |

## Sprawdzanie dostępności API

Rozszerzenia powinny zawsze sprawdzać dostępność `Spicetify` przed użyciem:

```js
(function () {
  function init() {
    if (typeof Spicetify === 'undefined' || !Spicetify.Player) {
      setTimeout(init, 500);
      return;
    }
    // ... twój kod
  }
  init();
})();
```

Pełna dokumentacja API dostępna jest w [dokumentacji deweloperskiej](https://spicetify.app/docs/development/api/).