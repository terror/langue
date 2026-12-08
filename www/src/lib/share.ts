import type { File } from './files';

export const tabs = [
  'tree',
  'outline',
  'rust',
  'tree-sitter',
  'lark',
  'gbnf',
] as const;

export type Tab = (typeof tabs)[number];

export type State = {
  files: File[];
  grammars: File[];
  tab: Tab;
};

type Encoded = {
  f?: unknown;
  g: unknown;
  i?: string;
  tab: Tab;
};

const isTab = (value: unknown): value is Tab =>
  tabs.some((tab) => tab === value);

const isFiles = (value: unknown): value is [string, string][] =>
  Array.isArray(value) &&
  value.length > 0 &&
  value.every(
    (file) =>
      Array.isArray(file) &&
      file.length === 2 &&
      typeof file[0] === 'string' &&
      typeof file[1] === 'string'
  );

const grammars = (g: unknown): File[] | undefined => {
  if (isFiles(g)) {
    return g.map(([name, text]) => ({ name, text }));
  }

  if (typeof g === 'string') {
    return [{ name: 'grammar.langue', text: g }];
  }

  return undefined;
};

const files = ({ f, i }: Partial<Encoded>): File[] | undefined => {
  if (isFiles(f)) {
    return f.map(([name, text]) => ({ name, text }));
  }

  if (typeof i === 'string') {
    return [{ name: 'input', text: i }];
  }

  return undefined;
};

const base64url = (bytes: Uint8Array) => {
  let binary = '';

  for (const byte of bytes) {
    binary += String.fromCharCode(byte);
  }

  return btoa(binary)
    .replaceAll('+', '-')
    .replaceAll('/', '_')
    .replace(/=+$/, '');
};

const bytes = (text: string) => {
  const binary = atob(text.replaceAll('-', '+').replaceAll('_', '/'));

  return Uint8Array.from(binary, (character) => character.charCodeAt(0));
};

const transform = async (
  data: Uint8Array<ArrayBuffer>,
  stream: CompressionStream | DecompressionStream
) =>
  new Uint8Array(
    await new Response(
      new Blob([data]).stream().pipeThrough(stream)
    ).arrayBuffer()
  );

export const serialize = (state: State) => {
  const encoded: Encoded = {
    f: state.files.map((file) => [file.name, file.text]),
    g: state.grammars.map((grammar) => [grammar.name, grammar.text]),
    tab: state.tab,
  };

  return JSON.stringify(encoded);
};

export const deserialize = (json: string): State | undefined => {
  try {
    const encoded = JSON.parse(json) as Partial<Encoded>;

    const { tab } = encoded;

    const decoded = files(encoded);

    const grammar = grammars(encoded.g);

    if (grammar === undefined || decoded === undefined || !isTab(tab)) {
      return undefined;
    }

    return { files: decoded, grammars: grammar, tab };
  } catch {
    return undefined;
  }
};

export const encode = async (state: State) => {
  return base64url(
    await transform(
      new TextEncoder().encode(serialize(state)),
      new CompressionStream('deflate-raw')
    )
  );
};

export const decode = async (hash: string): Promise<State | undefined> => {
  try {
    return deserialize(
      new TextDecoder('utf-8', { fatal: true }).decode(
        await transform(bytes(hash), new DecompressionStream('deflate-raw'))
      )
    );
  } catch {
    return undefined;
  }
};
