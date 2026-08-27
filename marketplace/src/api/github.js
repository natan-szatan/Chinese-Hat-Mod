import axios from 'axios';

const BASE = 'https://api.github.com';
const HEADERS = { 'User-Agent': 'spicetify-marketplace' };

function toTheme(entry) {
  return {
    name: entry.name,
    description: entry.description || 'A Spicetify theme.',
    screenshots: entry.screenshots || [],
  };
}

export async function fetchThemes() {
  const { data } = await axios.get(`${BASE}/repos/spicetify/themes/contents`, {
    headers: HEADERS,
  });
  return data
    .filter((item) => item.type === 'dir')
    .map((item) => toTheme(item));
}

export async function fetchThemeScreenshots(themeName) {
  const { data } = await axios.get(
    `${BASE}/repos/spicetify/themes/contents/${themeName}/screenshots`,
    { headers: HEADERS }
  );
  return data
    .filter((item) => item.type === 'file')
    .map((item) => item.download_url)
    .filter(Boolean);
}

export async function fetchExtensions() {
  const { data } = await axios.get(
    `${BASE}/repos/spicetify/extensions/contents`,
    { headers: HEADERS }
  );
  return data
    .filter((item) => item.name.endsWith('.js'))
    .map((item) => ({
      name: item.name.replace(/\.js$/, ''),
      description: 'A Spicetify extension.',
    }));
}