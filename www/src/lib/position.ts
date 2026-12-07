export type Position = {
  column: number;
  line: number;
};

export const position = (text: string, offset: number): Position => {
  const before = text.slice(0, offset);
  const start = before.lastIndexOf('\n') + 1;

  return {
    column: offset - start + 1,
    line: before.split('\n').length,
  };
};
