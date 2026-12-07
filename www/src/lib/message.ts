export type Segment = {
  code: boolean;
  text: string;
};

export const segments = (message: string): Segment[] =>
  message
    .split('`')
    .map((text, index) => ({ code: index % 2 === 1, text }))
    .filter((segment) => segment.text !== '');
