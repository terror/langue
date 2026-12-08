import { langue } from './examples';
import init, { Playground } from './langue-wasm/langue_wasm.js';
import { build } from './tree';
import type { Analysis, Diagnostic, Generated } from './types';

export const ready = init();

export class Session {
  #playground = new Playground();

  static generate(grammar: string, backend: string): Generated {
    return Playground.generate(grammar, backend);
  }

  analyze(text: string) {
    const analysis: Analysis | undefined =
      this.#playground.analyze(text) ?? undefined;

    return analysis && { ...analysis, tree: build(analysis.tree) };
  }

  compile(grammar: string): Diagnostic[] {
    return this.#playground.compile(grammar);
  }

  format(text: string): string | undefined {
    return this.#playground.format(text);
  }
}

export const highlighter = ready.then(() => {
  const session = new Session();
  session.compile(langue);
  return session;
});

export const hasErrors = (diagnostics: Diagnostic[]) =>
  diagnostics.some((diagnostic) => diagnostic.severity === 'error');
