import { useState } from 'react';

import { type Session, hasErrors } from './langue';

export const useGrammar = (session: Session, initial: string) => {
  const [grammar, setGrammar] = useState(initial);

  const [diagnostics, setDiagnostics] = useState(() =>
    session.compile(initial)
  );

  const [valid, setValid] = useState(() =>
    hasErrors(diagnostics) ? undefined : initial
  );

  const compile = (text: string, fallback: string | undefined) => {
    const diagnostics = session.compile(text);

    setGrammar(text);
    setDiagnostics(diagnostics);
    setValid(hasErrors(diagnostics) ? fallback : text);
  };

  return {
    change: (text: string) => compile(text, valid),
    diagnostics,
    grammar,
    load: (text: string) => compile(text, undefined),
    stale: valid !== undefined && hasErrors(diagnostics),
    valid,
  };
};
