import type { ReactNode } from 'react';
import {
  Group,
  Panel,
  Separator,
  useDefaultLayout,
} from 'react-resizable-panels';

type Props = {
  grammar: ReactNode;
  id: string;
  input: ReactNode;
  output: ReactNode;
  stacked?: boolean;
};

const separator =
  'bg-border hover:bg-accent data-[separator=active]:bg-accent focus-visible:bg-accent transition-colors outline-none';

const Columns = ({ grammar, id, input, output }: Props) => {
  const columns = useDefaultLayout({
    id: `${id}-columns`,
    storage: localStorage,
  });

  const rows = useDefaultLayout({ id: `${id}-rows`, storage: localStorage });

  return (
    <Group
      className='min-h-0 flex-1'
      defaultLayout={columns.defaultLayout}
      onLayoutChanged={columns.onLayoutChanged}
      orientation='horizontal'
    >
      <Panel defaultSize='50' id='grammar' minSize='20'>
        {grammar}
      </Panel>
      <Separator className={`w-px ${separator}`} />
      <Panel defaultSize='50' id='right' minSize='20'>
        <Group
          className='h-full'
          defaultLayout={rows.defaultLayout}
          onLayoutChanged={rows.onLayoutChanged}
          orientation='vertical'
        >
          <Panel defaultSize='50' id='input' minSize='15'>
            {input}
          </Panel>
          <Separator className={`h-px ${separator}`} />
          <Panel defaultSize='50' id='output' minSize='15'>
            {output}
          </Panel>
        </Group>
      </Panel>
    </Group>
  );
};

const Stack = ({ grammar, id, input, output }: Props) => {
  const stack = useDefaultLayout({ id: `${id}-stack`, storage: localStorage });

  return (
    <Group
      className='min-h-0 flex-1'
      defaultLayout={stack.defaultLayout}
      onLayoutChanged={stack.onLayoutChanged}
      orientation='vertical'
    >
      <Panel defaultSize='38' id='grammar' minSize='15'>
        {grammar}
      </Panel>
      <Separator className={`h-px ${separator}`} />
      <Panel defaultSize='24' id='input' minSize='15'>
        {input}
      </Panel>
      <Separator className={`h-px ${separator}`} />
      <Panel defaultSize='38' id='output' minSize='15'>
        {output}
      </Panel>
    </Group>
  );
};

export const Panes = (props: Props) =>
  props.stacked ? <Stack {...props} /> : <Columns {...props} />;
