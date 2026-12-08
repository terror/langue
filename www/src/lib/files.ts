export type File = {
  name: string;
  text: string;
};

export const equal = (left: File[], right: File[]) =>
  left.length === right.length &&
  left.every(
    (file, index) =>
      file.name === right[index].name && file.text === right[index].text
  );

export const renamable = (names: string[], name: string) =>
  name.trim() === name &&
  name !== '' &&
  !name.endsWith('/') &&
  !names.includes(name);

export const untitled = (names: string[], template: string) => {
  const dot = template.lastIndexOf('.');

  const extension = dot > 0 ? template.slice(dot) : '';

  for (let index = 1; ; index++) {
    const name = `untitled${index === 1 ? '' : `-${index}`}${extension}`;

    if (!names.includes(name)) {
      return name;
    }
  }
};

export const uri = (name: string) => new URL(name, 'file:///').href;
