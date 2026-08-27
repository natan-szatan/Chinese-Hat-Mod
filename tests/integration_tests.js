/**
 * Integration tests for the Spicetify Marketplace.
 *
 * Renders the React application, simulates clicks and verifies that the
 * theme list is fetched and displayed.
 */

import React from 'react';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';

import App from '../marketplace/src/App.jsx';
import * as github from '../marketplace/src/api/github.js';

const FAKE_THEMES = [
  { name: 'dark', description: 'A dark theme.', screenshots: [] },
  { name: 'light', description: 'A light theme.', screenshots: [] },
];

const FAKE_EXTENSIONS = [
  { name: 'adblock', description: 'Blocks ads.' },
  { name: 'fullscreen', description: 'Fullscreen.' },
];

describe('Marketplace integration tests', () => {
  beforeEach(() => {
    jest
      .spyOn(github, 'fetchThemes')
      .mockResolvedValue(FAKE_THEMES);
    jest
      .spyOn(github, 'fetchExtensions')
      .mockResolvedValue(FAKE_EXTENSIONS);
  });

  afterEach(() => {
    jest.restoreAllMocks();
  });

  test('renders the header', async () => {
    render(<App />);
    expect(await screen.findByText('Spicetify Marketplace')).toBeInTheDocument();
  });

  test('loads and displays the list of themes', async () => {
    render(<App />);
    expect(await screen.findByText('dark')).toBeInTheDocument();
    expect(screen.getByText('light')).toBeInTheDocument();
    expect(github.fetchThemes).toHaveBeenCalledTimes(1);
  });

  test('search filters the displayed themes', async () => {
    render(<App />);
    await screen.findByText('dark');

    const input = screen.getByPlaceholderText('Search themes and extensions…');
    fireEvent.change(input, { target: { value: 'light' } });

    await waitFor(() => {
      expect(screen.queryByText('dark')).not.toBeInTheDocument();
      expect(screen.getByText('light')).toBeInTheDocument();
    });
  });

  test('clicking Install toggles button state', async () => {
    render(<App />);
    const installButtons = await screen.findAllByRole('button', { name: 'Install' });
    expect(installButtons.length).toBeGreaterThan(0);

    fireEvent.click(installButtons[0]);

    expect(screen.getAllByRole('button', { name: 'Installed' }).length).toBeGreaterThan(0);
  });

  test('displays extensions section', async () => {
    render(<App />);
    expect(await screen.findByText('adblock')).toBeInTheDocument();
    expect(screen.getByText('fullscreen')).toBeInTheDocument();
  });

  test('shows an error message when the API fails', async () => {
    jest
      .spyOn(github, 'fetchThemes')
      .mockRejectedValue(new Error('network down'));

    render(<App />);
    expect(await screen.findByText(/failed to load: network down/i)).toBeInTheDocument();
  });
});