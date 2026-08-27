import React, { useEffect, useState } from 'react';
import { fetchThemes, fetchExtensions } from './api/github.js';
import ThemeCard from './components/ThemeCard.jsx';
import ExtensionCard from './components/ExtensionCard.jsx';
import SearchBar from './components/SearchBar.jsx';
import Header from './components/Header.jsx';

export default function App() {
  const [themes, setThemes] = useState([]);
  const [extensions, setExtensions] = useState([]);
  const [search, setSearch] = useState('');
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    async function load() {
      try {
        const [themeData, extData] = await Promise.all([
          fetchThemes(),
          fetchExtensions(),
        ]);
        setThemes(themeData);
        setExtensions(extData);
      } catch (err) {
        setError(err.message);
      } finally {
        setLoading(false);
      }
    }
    load();
  }, []);

  const filteredThemes = themes.filter((theme) =>
    theme.name.toLowerCase().includes(search.toLowerCase())
  );

  if (loading) {
    return (
      <div className="min-h-screen bg-neutral-950 text-neutral-100 flex items-center justify-center">
        <p className="text-lg">Loading Marketplace…</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="min-h-screen bg-neutral-950 text-neutral-100 flex items-center justify-center">
        <p className="text-red-400">Failed to load: {error}</p>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-neutral-950 text-neutral-100">
      <Header />
      <main className="max-w-6xl mx-auto px-6 py-8">
        <SearchBar value={search} onChange={setSearch} />
        <h2 className="text-2xl font-bold mt-10 mb-4">Themes ({filteredThemes.length})</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
          {filteredThemes.map((theme) => (
            <ThemeCard key={theme.name} theme={theme} />
          ))}
        </div>

        <h2 className="text-2xl font-bold mt-14 mb-4">Extensions ({extensions.length})</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
          {extensions.map((ext) => (
            <ExtensionCard key={ext.name} extension={ext} />
          ))}
        </div>
      </main>
    </div>
  );
}