import React from 'react';

export default function ExtensionCard({ extension }) {
  const [enabled, setEnabled] = React.useState(false);

  const toggle = () => setEnabled((value) => !value);

  return (
    <article className="card bg-neutral-900 rounded-xl border border-neutral-800 p-4">
      <div className="flex items-start justify-between">
        <div>
          <h3 className="font-semibold">{extension.name}</h3>
          <p className="text-sm text-neutral-400 mt-1">{extension.description}</p>
        </div>
        <button
          onClick={toggle}
          aria-pressed={enabled}
          className={`w-12 h-6 rounded-full relative transition-colors ${
            enabled ? 'bg-[#1db954]' : 'bg-neutral-700'
          }`}
        >
          <span
            className={`absolute top-0.5 w-5 h-5 bg-white rounded-full transition-all ${
              enabled ? 'left-6' : 'left-0.5'
            }`}
          />
        </button>
      </div>
    </article>
  );
}