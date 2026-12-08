import { langue } from './examples';
import type { File } from './files';
import init, { Playground } from './langue-wasm/langue_wasm.js';
import { build } from './tree';
import type { Analysis, Diagnostic, Generated } from './types';

export const ready = init();

export class Session {
  #playground = new Playground();

  static generate(grammars: File[], backend: string): Generated {
    return Playground.generate(grammars, backend);
  }

  analyze(text: string) {
    const analysis: Analysis | undefined =
      this.#playground.analyze(text) ?? undefined;

    return analysis && { ...analysis, tree: build(analysis.tree) };
  }

  compile(grammars: File[]): Diagnostic[][] {
    return this.#playground.compile(grammars);
  }

  format(text: string): string | undefined {
    return this.#playground.format(text);
  }
}

export const highlighter = ready.then(() => {
  const session = new Session();
  session.compile([{ name: 'langue.langue', text: langue }]);
  return session;
});

export const hasErrors = (diagnostics: Diagnostic[]) =>
  diagnostics.some((diagnostic) => diagnostic.severity === 'error');
