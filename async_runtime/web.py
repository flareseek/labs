import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class SlowHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        print(f"[요청 도착] {self.path} -> 1초 대기 시작")
        time.sleep(1)

        body = f"Hello! You requested: {self.path}\n".encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", 8000), SlowHandler)
    print("서버 실행 중: http://127.0.0.1:8000")
    server.serve_forever()

