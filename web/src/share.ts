// A state in a URL: JSON, deflated, as base64url, after "#s=".
const toB64 = (b: Uint8Array) => {
  let s = "";
  for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode(...b.subarray(i, i + 0x8000));
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
};
const fromB64 = (s: string) => Uint8Array.from(atob(s.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));
const run = async (input: Uint8Array, stream: CompressionStream | DecompressionStream) =>
  new Uint8Array(await new Response(new Blob([input as BlobPart]).stream().pipeThrough(stream)).arrayBuffer());

export async function encodeState(state: object): Promise<string> {
  return `#s=${toB64(await run(new TextEncoder().encode(JSON.stringify(state)), new CompressionStream("deflate")))}`;
}

/** The state in a URL hash, or null when it has none or it does not read. */
export async function decodeState(hash: string): Promise<unknown | null> {
  const m = /^#s=([\w-]+)$/.exec(hash);
  if (!m) return null;
  try {
    return JSON.parse(new TextDecoder().decode(await run(fromB64(m[1]!), new DecompressionStream("deflate"))));
  } catch {
    return null;
  }
}
