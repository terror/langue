import { useMemo } from 'react';

import { connect } from './lsp';

export const useLsp = (grammar: string | undefined) =>
  useMemo(
    () => (grammar === undefined ? undefined : connect(grammar)),
    [grammar]
  );
