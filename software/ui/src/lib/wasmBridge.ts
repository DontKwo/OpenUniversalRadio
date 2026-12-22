interface OurWasmExports {
  default: () => Promise<unknown>;
  wasm_set_clock_ms: (ms: number) => void;
  wasm_dispatch_api: (method: string, path: string, bodyJson: string) => string;
  wasm_step_frame: () => string;
}

let wasmModulePromise: Promise<OurWasmExports> | null = null;

export function isStaticClientOrigin(): boolean {
  if (typeof window === 'undefined') {
    return false;
  }
  const proto = window.location.protocol;
  const host = window.location.hostname;
  return !proto.startsWith('http') || host === 'dontkwo.github.io' || host === 'appassets.androidplatform.net';
}

async function ensureWasmReady(): Promise<OurWasmExports> {
  if (!wasmModulePromise) {
    wasmModulePromise = (async (): Promise<OurWasmExports> => {
      const mod = (await import('../wasm/our_wasm.js')) as unknown as OurWasmExports;
      await mod.default();
      mod.wasm_set_clock_ms(Date.now());
      return mod;
    })();
  }
  return wasmModulePromise;
}

export async function handleWasmApi(
  method: string,
  path: string,
  payload?: unknown,
): Promise<unknown> {
  const wasmMod = await ensureWasmReady();
  wasmMod.wasm_set_clock_ms(Date.now());
  const bodyJson = payload !== undefined ? JSON.stringify(payload) : '{}';
  const rawJson = wasmMod.wasm_dispatch_api(method, path, bodyJson);
  return JSON.parse(rawJson) as unknown;
}

export async function stepWasmFrame(): Promise<unknown> {
  const wasmMod = await ensureWasmReady();
  wasmMod.wasm_set_clock_ms(Date.now());
  const rawJson = wasmMod.wasm_step_frame();
  return JSON.parse(rawJson) as unknown;
}
