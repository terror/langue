import { useMemo } from 'react';

import { connect } from './lsp';

export const useLsp = (grammar: string | undefined, uri: string) =>
  useMemo(
    () => (grammar === undefined ? [] : connect(grammar, uri)),
    [grammar, uri]
  );
