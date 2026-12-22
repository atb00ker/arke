import type { Actions, Answer, Call } from "@web/engine/worker";

/** A failure in words for the person, with the stable code of the library when it has one. */
export class EngineError extends Error {
  readonly code: string | undefined;

  constructor(message: string, code?: string) {
    super(message);
    this.code = code;
  }
}

let library: Promise<WebAssembly.Module> | undefined;

/** Gets the library once. Afterwards the page also works without a connection. */
export function loadLibrary(): Promise<WebAssembly.Module> {
  library ??= download().catch((error) => {
    library = undefined;
    throw error;
  });
  return library;
}

async function download(): Promise<WebAssembly.Module> {
  try {
    // biome-ignore lint/style/noRestrictedGlobals: The only request of the app, for its own file.
    const response = await fetch(new URL("@wasm/arke_wasm_bg.wasm", import.meta.url));
    if (!response.ok) throw new Error(`status ${response.status}`);
    return await WebAssembly.compile(await response.arrayBuffer());
  } catch {
    throw new EngineError("Arke could not load completely. Check the connection and try again.");
  }
}

// One worker waits, so that its code is in the browser's cache before the connection goes away.
let spare = startWorker();

function startWorker(): Worker {
  return new Worker(new URL("./worker.ts", import.meta.url));
}

function takeWorker(): Worker {
  const worker = spare;
  spare = startWorker();
  return worker;
}

type Result<Name extends keyof Actions> = Awaited<ReturnType<Actions[Name]>>;

/** Runs one action of the library in a worker of its own. */
export async function run<Name extends keyof Actions>(
  name: Name,
  ...input: Parameters<Actions[Name]>
): Promise<Result<Name>> {
  const module = await loadLibrary();
  const worker = takeWorker();
  try {
    return await new Promise<Result<Name>>((resolve, reject) => {
      worker.onmessage = ({ data }: MessageEvent<Answer>) => {
        if (data.ok) resolve(data.value as Result<Name>);
        else if (data.code) reject(new EngineError(data.message, data.code));
        else reject(unexpected());
      };
      worker.onerror = () => reject(unexpected());
      worker.postMessage({ module, name, input } satisfies Call);
    });
  } finally {
    worker.terminate();
  }
}

function unexpected(): EngineError {
  return new EngineError(
    "This did not work. The device may be short of memory, or the file cannot be read. Nothing was changed."
  );
}
