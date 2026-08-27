/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ['./public/**/*.html', './src/**/*.{js,jsx}'],
  theme: {
    extend: {
      colors: {
        spotify: '#1db954',
      },
    },
  },
  plugins: [],
};