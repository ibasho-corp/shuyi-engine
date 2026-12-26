"""The servers of the install scripts' redirect tests (ticket 3562).

An HTTPS server on localhost:18443, with the certificate and key given,
sends every request on to a plain HTTP server on localhost:18080, which
appends each path it gets to the file `contacted` in the working folder
and sends it back to HTTPS under /final/, where the HTTPS server answers
with a body: HTTPS, then plain HTTP, then HTTPS again. A client that
follows redirects blindly ends on HTTPS with a file; one that refuses a
hop to plain HTTP never reaches the HTTP server. Under /sums-here/, the
HTTPS server answers SHA256SUMS itself, so that only the archive's
request is sent on: the case where the first download is fine.

Usage: python3 install-redirect-servers.py <cert.pem> <key.pem>
"""

import http.server
import ssl
import sys
import threading

TLS = "https://localhost:18443"
PLAIN = "http://localhost:18080"


class Plain(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        with open("contacted", "a", encoding="utf-8") as log:
            log.write(self.path + "\n")
        self.send_response(302)
        self.send_header("Location", TLS + "/final" + self.path)
        self.end_headers()


class Tls(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path.startswith("/sums-here/") and self.path.endswith("/SHA256SUMS"):
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"0000  shuyi-archive\n")
        elif self.path.startswith("/final/"):
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"came back to HTTPS through plain HTTP\n")
        else:
            self.send_response(302)
            self.send_header("Location", PLAIN + self.path)
            self.end_headers()


def main():
    cert, key = sys.argv[1], sys.argv[2]
    plain = http.server.HTTPServer(("127.0.0.1", 18080), Plain)
    tls = http.server.HTTPServer(("127.0.0.1", 18443), Tls)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(cert, key)
    tls.socket = context.wrap_socket(tls.socket, server_side=True)
    threading.Thread(target=plain.serve_forever, daemon=True).start()
    tls.serve_forever()


if __name__ == "__main__":
    main()
