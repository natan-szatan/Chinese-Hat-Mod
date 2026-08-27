import React from 'react';

export default function SearchBar({ value, onChange }) {
  return (
    <div className="relative">
      <input
        type="search"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder="Search themes and extensions…"
        className="w-full px-4 py-3 rounded-xl bg-neutral-900 border border-neutral-800 focus:outline-none focus:ring-2 focus:ring-[#1db954] text-neutral-100 placeholder-neutral-500"
      />
    </div>
  );
}