// history — Record your listening history locally.
//
// Tracks every played song and stores it in localStorage so you can
// revisit what you have listened to.

(function history() {
  const STORAGE_KEY = 'spicetify.history';
  const MAX_ENTRIES = 200;

  const debug = (message) => {
    if (typeof console !== 'undefined') {
      console.log('[history]', message);
    }
  };

  const readHistory = () => {
    try {
      return JSON.parse(localStorage.getItem(STORAGE_KEY)) || [];
    } catch {
      return [];
    }
  };

  const writeHistory = (history) => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(history.slice(0, MAX_ENTRIES)));
  };

  const record = (track) => {
    if (!track || track.type === 'ad') {
      return;
    }

    const entry = {
      uri: track.uri,
      title: track.title || track.name || 'Unknown',
      artists: Array.isArray(track.artists) ? track.artists.map((a) => a.name).join(', ') : '',
      at: new Date().toISOString(),
    };

    const history = readHistory().filter((item) => item.uri !== entry.uri);
    history.unshift(entry);
    writeHistory(history);
    debug(`Recorded "${entry.title}" (${history.length} in history).`);
  };

  const init = () => {
    if (typeof Spicetify === 'undefined' || !Spicetify.Player) {
      setTimeout(init, 500);
      return;
    }

    Spicetify.Player.addEventListener('songchange', () => {
      record(Spicetify.Player.data?.track);
    });

    debug('Active. Listening history is being recorded.');
  };

  init();
})();