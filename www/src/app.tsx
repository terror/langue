import { HomePage } from '@/pages/home';
import { Suspense, lazy } from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router';

const DocsPage = lazy(() =>
  import('@/pages/docs').then(({ DocsPage }) => ({ default: DocsPage }))
);

const PlaygroundPage = lazy(() =>
  import('@/pages/playground').then(({ PlaygroundPage }) => ({
    default: PlaygroundPage,
  }))
);

export const App = () => (
  <BrowserRouter basename={import.meta.env.BASE_URL}>
    <Suspense fallback={<div className='bg-bg h-dvh' />}>
      <Routes>
        <Route element={<HomePage />} path='/' />
        <Route
          element={<Navigate replace to='/docs/introduction' />}
          path='/docs'
        />
        <Route element={<DocsPage />} path='/docs/:slug' />
        <Route element={<PlaygroundPage />} path='/playground' />
      </Routes>
    </Suspense>
  </BrowserRouter>
);
