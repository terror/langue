const media = window.matchMedia('(prefers-color-scheme: dark)');

const listeners = new Set<() => void>();

const apply = () => {
  const stored = localStorage.getItem('theme');

  const dark = stored === null ? media.matches : stored === 'dark';

  document.documentElement.classList.toggle('dark', dark);

  for (const listener of listeners) {
    listener();
  }
};

export const initializeTheme = () => {
  apply();
  media.addEventListener('change', apply);
};

export const subscribeTheme = (listener: () => void) => {
  listeners.add(listener);

  return () => {
    listeners.delete(listener);
  };
};

export const isDark = () => document.documentElement.classList.contains('dark');

export const toggleTheme = () => {
  localStorage.setItem('theme', isDark() ? 'light' : 'dark');
  apply();
};
