import { PlaygroundPage } from '@/pages/playground';
import { Suspense } from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router';

export const App = () => (
  <BrowserRouter>
    <Suspense fallback={<div className='bg-bg h-dvh' />}>
      <Routes>
        <Route element={<PlaygroundPage />} path='/playground' />
        <Route element={<Navigate replace to='/playground' />} path='*' />
      </Routes>
    </Suspense>
  </BrowserRouter>
);
