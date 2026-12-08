type Props<T extends string> = {
  onSelect: (value: T) => void;
  selected: T;
  tabs: readonly { label: string; value: T }[];
};

export const Tabs = <T extends string>({
  onSelect,
  selected,
  tabs,
}: Props<T>) => (
  <span className='flex h-9 items-stretch gap-4' role='tablist'>
    {tabs.map(({ label, value }) => (
      <button
        aria-selected={selected === value}
        className={`shrink-0 border-b-[1.5px] text-xs font-medium ${
          selected === value
            ? 'border-text text-text'
            : 'text-text-3 hover:text-text border-transparent'
        }`}
        key={value}
        onClick={() => onSelect(value)}
        role='tab'
        type='button'
      >
        {label}
      </button>
    ))}
  </span>
);
