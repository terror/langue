import { useState } from 'react';

import { type File, renamable, untitled } from './files';
import { type Session, hasErrors } from './langue';

export const useGrammar = (session: Session, initial: File[]) => {
  const [grammars, setGrammars] = useState(initial);

  const [active, setActive] = useState(0);

  const [diagnostics, setDiagnostics] = useState(() =>
    session.compile(initial)
  );

  const [valid, setValid] = useState(() =>
    hasErrors(diagnostics.flat()) ? undefined : initial
  );

  const compile = (files: File[], fallback: File[] | undefined) => {
    const diagnostics = session.compile(files);

    setGrammars(files);
    setDiagnostics(diagnostics);
    setValid(hasErrors(diagnostics.flat()) ? fallback : files);
  };

  const current = grammars[active] ?? grammars[0];

  const names = grammars.map((grammar) => grammar.name);

  return {
    active: grammars.indexOf(current),
    add: () => {
      compile(
        [...grammars, { name: untitled(names, current.name), text: '' }],
        valid
      );
      setActive(grammars.length);
    },
    change: (text: string) =>
      compile(
        grammars.map((grammar) =>
          grammar === current ? { ...grammar, text } : grammar
        ),
        valid
      ),
    close: (index: number) => {
      compile(
        grammars.filter((_, other) => other !== index),
        valid
      );

      if (index <= active && active > 0) {
        setActive(active - 1);
      }
    },
    count: diagnostics.flat().length,
    diagnostics: diagnostics[grammars.indexOf(current)] ?? [],
    grammar: current.text,
    grammars,
    load: (files: File[]) => {
      compile(files, undefined);
      setActive(0);
    },
    names,
    rename: (index: number, name: string) => {
      if (
        !renamable(
          names.filter((_, other) => other !== index),
          name
        )
      ) {
        return;
      }

      compile(
        grammars.map((grammar, other) =>
          other === index ? { ...grammar, name } : grammar
        ),
        valid
      );
    },
    select: setActive,
    stale: valid !== undefined && hasErrors(diagnostics.flat()),
    valid,
  };
};
