// fullscreen — Toggle the Spotify client into fullscreen mode.
//
// Adds a button to the top-right corner of the client that requests
// fullscreen using the standard Fullscreen API.

(function fullscreen() {
  const BUTTON_ID = 'spicetify-fullscreen-btn';

  const toggleFullscreen = () => {
    if (document.fullscreenElement) {
      document.exitFullscreen();
    } else {
      document.documentElement.requestFullscreen().catch(() => {});
    }
  };

  const createButton = () => {
    const existing = document.getElementById(BUTTON_ID);
    if (existing) {
      return existing;
    }

    const button = document.createElement('button');
    button.id = BUTTON_ID;
    button.title = 'Toggle fullscreen';
    button.textContent = '⛶';
    button.style.cssText =
      'position:fixed;top:12px;right:12px;z-index:9999;background:rgba(0,0,0,0.6);' +
      'color:#fff;border:none;border-radius:6px;padding:6px 10px;cursor:pointer;' +
      'font-size:16px;';

    button.addEventListener('click', toggleFullscreen);
    document.body.appendChild(button);
    return button;
  };

  const init = () => {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', () => createButton());
    } else {
      createButton();
    }
  };

  init();
})();