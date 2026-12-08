import { rust } from '@/lib/rust';
import { spans } from '@/lib/spans';
import type { Artifact } from '@/lib/types';
import { useMemo } from 'react';

export const Artifacts = ({ artifacts }: { artifacts: Artifact[] }) => {
  const highlights = useMemo(
    () =>
      artifacts.map((artifact) =>
        artifact.path.endsWith('.rs') ? rust(artifact.contents) : undefined
      ),
    [artifacts]
  );

  return (
    <div className='h-full overflow-auto p-5 font-mono text-xs leading-5'>
      {artifacts.map((artifact, index) => (
        <div className='mb-6' key={artifact.path}>
          {artifacts.length > 1 && (
            <div className='text-text-3 mb-2'>{artifact.path}</div>
          )}
          <pre>
            {highlights[index]
              ? spans(artifact.contents, highlights[index]).map((span, key) => (
                  <span className={span.name && `hl-${span.name}`} key={key}>
                    {span.text}
                  </span>
                ))
              : artifact.contents}
          </pre>
        </div>
      ))}
    </div>
  );
};
