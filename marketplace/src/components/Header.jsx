import React from 'react';

export default function Header() {
  return (
    <header className="bg-neutral-900 border-b border-neutral-800 sticky top-0 z-10">
      <div className="max-w-6xl mx-auto px-6 py-4 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <span className="w-9 h-9 rounded-full bg-[#1db954] flex items-center justify-center font-bold text-neutral-950">
            S
          </span>
          <div>
            <h1 className="text-lg font-bold leading-tight">Spicetify Marketplace</h1>
            <p className="text-sm text-neutral-400">Make Spotify truly yours.</p>
          </div>
        </div>
        <div className="flex gap-4 text-sm">
          <a href="#themes" className="hover:text-[#1db954] transition-colors">Themes</a>
          <a href="#extensions" className="hover:text-[#1db954] transition-colors">Extensions</a>
          <a
            href="https://spicetify.app"
            target="_blank"
            rel="noreferrer"
            className="px-4 py-2 bg-[#1db954] text-neutral-950 font-semibold rounded-full hover:bg-[#1ed760] transition-colors"
          >
            Install
          </a>
        </div>
      </div>
    </header>
  );
}