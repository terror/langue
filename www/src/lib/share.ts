export type State = {
  grammar: string;
  input: string;
  tab: string;
};

type Encoded = {
  g: string;
  i: string;
  tab: string;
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
  const encoded: Encoded = { g: state.grammar, i: state.input, tab: state.tab };

  return JSON.stringify(encoded);
};

export const deserialize = (json: string): State | undefined => {
  try {
    const { g, i, tab } = JSON.parse(json) as Partial<Encoded>;

    if (
      typeof g !== 'string' ||
      typeof i !== 'string' ||
      typeof tab !== 'string'
    ) {
      return undefined;
    }

    return { grammar: g, input: i, tab };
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
