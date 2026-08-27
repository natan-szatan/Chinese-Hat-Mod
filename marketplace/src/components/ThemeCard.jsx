import React from 'react';

export default function ThemeCard({ theme }) {
  const [installed, setInstalled] = React.useState(false);

  const handleInstall = () => {
    // In a real deployment this triggers `spicetify install <name>` via the CLI
    // bridge or shows instructions. For the web demo we toggle the button state.
    setInstalled(true);
  };

  return (
    <article className="card bg-neutral-900 rounded-xl overflow-hidden border border-neutral-800">
      <div className="h-32 bg-gradient-to-br from-[#1db954]/40 to-neutral-800 flex items-center justify-center">
        {theme.screenshots.length > 0 ? (
          <img
            src={theme.screenshots[0]}
            alt={theme.name}
            className="w-full h-full object-cover"
          />
        ) : (
          <span className="text-neutral-500 text-sm">No preview</span>
        )}
      </div>
      <div className="p-4">
        <h3 className="font-semibold truncate">{theme.name}</h3>
        <p className="text-sm text-neutral-400 mt-1 line-clamp-2">{theme.description}</p>
        <button
          onClick={handleInstall}
          disabled={installed}
          className={`mt-4 w-full py-2 rounded-full font-semibold transition-colors ${
            installed
              ? 'bg-neutral-700 text-neutral-300 cursor-default'
              : 'bg-[#1db954] text-neutral-950 hover:bg-[#1ed760]'
          }`}
        >
          {installed ? 'Installed' : 'Install'}
        </button>
      </div>
    </article>
  );
}