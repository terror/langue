import { Logo } from '@/components/logo';
import { isDark, toggleTheme } from '@/lib/theme';
import { Moon, Sun } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';

export const Header = ({ wide = false }: { wide?: boolean }) => {
  const [dark, setDark] = useState(isDark);

  return (
    <header>
      <div
        className={`mx-auto flex h-16 items-center gap-6 px-[clamp(20px,3vw,32px)] ${
          wide ? 'max-w-[1280px]' : 'max-w-[1120px]'
        }`}
      >
        <Link
          className='flex items-center gap-[7px] text-[17px] font-semibold tracking-[-0.015em]'
          to='/'
        >
          <Logo />
          langue
        </Link>
        <div className='flex-1' />
        <nav className='text-text-2 flex items-center gap-6 text-sm font-medium'>
          <Link className='hover:text-text' to='/docs'>
            Documentation
          </Link>
          <Link className='hover:text-text' to='/playground'>
            Playground
          </Link>
          <a
            className='hover:text-text'
            href='https://github.com/terror/langue'
          >
            GitHub
          </a>
        </nav>
        <button
          aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'}
          className='text-text-2 hover:bg-surface hover:text-text -mr-2 flex size-9 items-center justify-center rounded-md'
          onClick={() => {
            toggleTheme();
            setDark(isDark());
          }}
          type='button'
        >
          {dark ? <Sun className='size-4' /> : <Moon className='size-4' />}
        </button>
      </div>
    </header>
  );
};
