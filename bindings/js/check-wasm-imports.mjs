// The host gives the module only these functions. Refuse a build that needs more,
// such as a dependency that expects the wasm-bindgen runtime or a JS clock.
import { readFileSync } from 'node:fs';
const allowed = new Set(['fatoora_random_fill', 'diplomat_throw_error_js', ...['debug', 'error', 'info', 'log', 'warn'].map(level => `diplomat_console_${level}_js`)]);
for (const item of WebAssembly.Module.imports(new WebAssembly.Module(readFileSync(process.argv[2])))) {
  if (item.module !== 'env' || !allowed.has(item.name) || item.kind !== 'function') {
    throw new Error(`Unsupported WASM host import: ${item.module}.${item.name}`);
  }
}
