"""tests/delivery/serve.py <folder> <port>: answers the page's POST /call for publish.site and
publish.archive from the answers recorded in <folder> (tests/delivery/run.sh RECORD=...), for a
runner without a watane binary (Linux CI). Re-record when the steps of logic/src/publish.rs change."""
import http.server, json, sys

folder, port = sys.argv[1], int(sys.argv[2])
ANSWERS = {"publish.site": "site.json", "publish.archive": "archive.json"}


class Page(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        name = ANSWERS.get(body.get("fn"))
        data = open(f"{folder}/{name}", "rb").read() if name else b'{"error":{"code":"no_function"}}'
        self.send_response(200 if name else 404)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


http.server.ThreadingHTTPServer(("127.0.0.1", port), Page).serve_forever()
