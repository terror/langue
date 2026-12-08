import { highlighter } from '@/lib/langue';
import { rust } from '@/lib/rust';
import { spans } from '@/lib/spans';
import type { Highlight } from '@/lib/types';
import { useEffect, useState } from 'react';

export const Spans = ({
  highlights,
  text,
}: {
  highlights: Highlight[];
  text: string;
}) => (
  <pre className='overflow-x-auto p-5 font-mono text-[13px] leading-[1.7]'>
    {spans(text, highlights).map((span, index) => (
      <span className={span.name && `hl-${span.name}`} key={index}>
        {span.text}
      </span>
    ))}
  </pre>
);

export const RustCode = ({ text }: { text: string }) => (
  <Spans highlights={rust(text)} text={text} />
);

export const Code = ({ text }: { text: string }) => {
  const [highlights, setHighlights] = useState<Highlight[]>([]);

  useEffect(() => {
    let live = true;

    highlighter.then((session) => {
      if (live) {
        setHighlights(session.analyze(text)?.highlights ?? []);
      }
    });

    return () => {
      live = false;
    };
  }, [text]);

  return <Spans highlights={highlights} text={text} />;
};
