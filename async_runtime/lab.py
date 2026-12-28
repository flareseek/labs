import socket
import time
from selectors import EVENT_READ, EVENT_WRITE, DefaultSelector


class Future:
    def __init__(self):
       self._callbacks = []

    def add_done_callback(self, cb):
        self._callbacks.append(cb)

    def resolve(self):
        for callback in self._callbacks:
            callback()

selector = DefaultSelector()

def get(path):
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setblocking(False)
    try:
        sock.connect(('localhost', 8000))
    except BlockingIOError:
        pass

    future = Future()
    future.add_done_callback(lambda: connected(sock, path))
    selector.register(sock.fileno(), EVENT_WRITE, data=future)

def read_chunk(sock, chunks):
    chunk = sock.recv(1000)
    if chunk:
        chunks.append(chunk)
        future = Future()
        future.add_done_callback(lambda: read_chunk(sock, chunks))
        selector.modify(sock.fileno(), EVENT_READ, data=future)
    else:
        selector.unregister(sock.fileno())
        sock.close()
        print((b''.join(chunks)).decode().split('\n')[0])

def connected(sock, path):
    # selector.unregister(sock.fileno())
    request = f'GET {path} HTTP/1.0\r\n\r\n'
    sock.send(request.encode())

    chunks = []
    future = Future()
    future.add_done_callback(lambda: read_chunk(sock, chunks))
    # 해당 fd의 감시 이벤트를 READ 로 변경, READ 이벤트 감지되면 cb 실행
    selector.modify(sock.fileno(), EVENT_READ, data=future)
    # selector.register(sock.fileno(), EVENT_READ, data=cb)

start = time.time()
get('/foo')
get('/bar')

while selector.get_map():
    for event, _ in selector.select():
        future = event.data
        future.resolve()

print('took %.2f second' % (time.time() - start))
