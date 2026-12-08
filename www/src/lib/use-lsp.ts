import { useMemo } from 'react';

import type { File } from './files';
import { connect } from './lsp';

export const useLsp = (grammars: File[] | undefined) =>
  useMemo(
    () => (grammars === undefined ? undefined : connect(grammars)),
    [grammars]
  );
