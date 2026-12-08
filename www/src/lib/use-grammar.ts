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

  const change = (text: string) => {
    const diagnostics = session.compile(text);

    setGrammar(text);
    setDiagnostics(diagnostics);

    if (!hasErrors(diagnostics)) {
      setValid(text);
    }
  };

  return {
    change,
    diagnostics,
    grammar,
    stale: valid !== undefined && hasErrors(diagnostics),
    valid,
  };
};
