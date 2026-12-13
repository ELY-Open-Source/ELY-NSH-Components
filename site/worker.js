// Serves `/snap/<sha256>.png` from the R2 bucket bound as SNAP; every other request goes to the static assets.
const SNAP = /^\/snap\/([0-9a-f]{64})\.png$/;

export default {
  async fetch(request, env) {
    const found = SNAP.exec(new URL(request.url).pathname);
    if (!found) return env.ASSETS.fetch(request);
    if (request.method !== "GET" && request.method !== "HEAD") return new Response(null, { status: 405, headers: { Allow: "GET, HEAD" } });
    const object = await env.SNAP.get(`${found[1]}.png`, { onlyIf: request.headers });
    if (!object) return new Response(null, { status: 404 });
    const headers = new Headers({ "Content-Type": "image/png", "Cache-Control": "public, max-age=31536000, immutable", ETag: object.httpEtag });
    // Without a body the If-None-Match (or another precondition) matched, so the cached copy stands.
    if (!("body" in object)) return new Response(null, { status: 304, headers });
    if (request.method === "HEAD") {
      await object.body.cancel();
      return new Response(null, { headers });
    }
    return new Response(object.body, { headers });
  },
};
