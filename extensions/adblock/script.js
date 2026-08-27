// adblock — Block audio advertisements in Spotify.
//
// This extension listens for advertisement events emitted by the Spotify
// player and skips them, keeping the music playing without interruptions.

(function adblock() {
  const debug = (message) => {
    if (typeof console !== 'undefined') {
      console.log('[adblock]', message);
    }
  };

  const isAd = (track) =>
    track && (track.type === 'ad' || track.isAd === true || track.uri?.startsWith('spotify:ad'));

  const skipAd = (player) => {
    if (player && player.next) {
      debug('Skipping advertisement.');
      player.next();
    }
  };

  const init = () => {
    if (typeof Spicetify === 'undefined' || !Spicetify.Player) {
      setTimeout(init, 500);
      return;
    }

    const player = Spicetify.Player;

    player.addEventListener('songchange', () => {
      const track = player.data?.track;
      if (isAd(track)) {
        skipAd(player);
      }
    });

    debug('Active. Ads will be skipped automatically.');
  };

  init();
})();