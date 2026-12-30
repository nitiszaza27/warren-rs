// What web/src/lib/api.ts is to the website: the same `request`, so that its call engines (web/src/lib/realtime/engine-*.ts) run here as they are.
// Who is asking is not known here. In an app the shell puts the token on it on the way out (apple/shell/Live.swift), in a browser the cookie does.
export class ApiError extends Error {
  constructor(readonly status: number, readonly code: string, message: string) {
    super(message);
  }
}
/** in a browser: what is said while the page goes away has to go on without it (in an app the shell says it) */
const page = location.protocol.startsWith('http');
export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const headers: Record<string, string> = method === 'GET' ? {} : { 'X-Warren': '1' };
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  let r: Response;
  try {
    r = await fetch(`/api${path}`, { method, headers, credentials: 'same-origin', ...(page && path.endsWith('/leave') ? { keepalive: true } : {}), ...(body === undefined ? {} : { body: JSON.stringify(body) }) });
  } catch {
    throw new ApiError(0, 'net', 'no answer');
  }
  const said = r.status === 204 ? undefined : await r.json().catch(() => undefined);
  // (a shell that got no answer says 0 or 599)
  if (!r.ok) throw new ApiError(r.status, (said as { error?: { code?: string } } | undefined)?.error?.code ?? (r.status === 599 ? 'net' : `http_${r.status}`), 'refused');
  return said as T;
}
