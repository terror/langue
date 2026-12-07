import { HomePage } from '@/pages/home';
import { Suspense, lazy } from 'react';
import { BrowserRouter, Route, Routes } from 'react-router';

const PlaygroundPage = lazy(() =>
  import('@/pages/playground').then(({ PlaygroundPage }) => ({
    default: PlaygroundPage,
  }))
);

export const App = () => (
  <BrowserRouter>
    <Suspense fallback={<div className='bg-bg h-dvh' />}>
      <Routes>
        <Route element={<HomePage />} path='/' />
        <Route element={<PlaygroundPage />} path='/playground' />
      </Routes>
    </Suspense>
  </BrowserRouter>
);
