// Tiny static server for the shorts folder (ES modules can't load from file://).
import http from "node:http"; import fs from "node:fs"; import path from "node:path";
const types = { ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".json": "application/json" };
export function serve(root) {
  return new Promise((res) => {
    const s = http.createServer((req, out) => {
      const f = path.join(root, decodeURIComponent(new URL(req.url, "http://x").pathname));
      if (!f.startsWith(root) || !fs.existsSync(f)) { out.writeHead(404); return out.end(); }
      out.writeHead(200, { "content-type": types[path.extname(f)] || "application/octet-stream" });
      fs.createReadStream(f).pipe(out);
    }).listen(0, () => res({ url: `http://localhost:${s.address().port}`, close: () => s.close() }));
  });
}
