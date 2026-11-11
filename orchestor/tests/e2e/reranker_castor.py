"""Reranker local determinista para la prueba de integración de Castor."""

import json
from http.server import BaseHTTPRequestHandler, HTTPServer


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        payload = json.dumps({"results": [
            {"index": i, "relevance_score": 4.2 if i == 0 else 0.1}
            for i, _ in enumerate(data["documents"])
        ]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)


HTTPServer(("127.0.0.1", 18474), Handler).serve_forever()
