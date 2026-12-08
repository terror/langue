export const step = (key: string, index: number, count: number) => {
  switch (key) {
    case 'ArrowDown':
      return index + 1 >= count ? 0 : index + 1;
    case 'ArrowUp':
      return index <= 0 ? count - 1 : index - 1;
    case 'End':
      return count - 1;
    case 'Home':
      return 0;
    default:
      return undefined;
  }
};
