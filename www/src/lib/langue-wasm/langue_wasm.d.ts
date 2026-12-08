/* tslint:disable */
/* eslint-disable */

export class LanguageServer {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * # Errors
     *
     * Returns a `JsError` if serialization fails.
     */
    document(uri: string): any;
    handle(message: string): string[];
    constructor(sources: any);
}

export class Playground {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * # Errors
     *
     * Returns a `JsError` if serialization fails.
     */
    analyze(text: string): any;
    /**
     * # Errors
     *
     * Returns a `JsError` if serialization fails.
     */
    compile(sources: any): any;
    format(text: string): string | undefined;
    /**
     * # Errors
     *
     * Returns a `JsError` if serialization fails.
     */
    static generate(sources: any, backend: string): any;
    constructor();
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_languageserver_free: (a: number, b: number) => void;
    readonly __wbg_playground_free: (a: number, b: number) => void;
    readonly languageserver_document: (a: number, b: number, c: number) => [number, number, number];
    readonly languageserver_handle: (a: number, b: number, c: number) => [number, number];
    readonly languageserver_new: (a: any) => [number, number, number];
    readonly playground_analyze: (a: number, b: number, c: number) => [number, number, number];
    readonly playground_compile: (a: number, b: any) => [number, number, number];
    readonly playground_format: (a: number, b: number, c: number) => [number, number];
    readonly playground_generate: (a: any, b: number, c: number) => [number, number, number];
    readonly playground_new: () => number;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
