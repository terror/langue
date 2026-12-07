const media = window.matchMedia('(prefers-color-scheme: dark)');

const apply = () => {
  const stored = localStorage.getItem('theme');

  const dark = stored === null ? media.matches : stored === 'dark';

  document.documentElement.classList.toggle('dark', dark);
};

export const initializeTheme = () => {
  apply();
  media.addEventListener('change', apply);
};

export const isDark = () => document.documentElement.classList.contains('dark');

export const toggleTheme = () => {
  localStorage.setItem('theme', isDark() ? 'light' : 'dark');
  apply();
};
