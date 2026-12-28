import socket
import time
from selectors import EVENT_READ, EVENT_WRITE, DefaultSelector

selector = DefaultSelector()
def get(path):
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setblocking(False)
    try:
        sock.connect(('localhost', 8000))
    except BlockingIOError:
        pass

    selector.register(sock.fileno(), EVENT_WRITE)
    selector.select()
    selector.unregister(sock.fileno())
    request = f'GET {path} HTTP/1.0\r\n\r\n'
    sock.send(request.encode())

    chunks = []
    while True:
        selector.register(sock.fileno(), EVENT_READ)
        selector.select()
        selector.unregister(sock.fileno())

        chunk = sock.recv(1000)
        if not chunk:
            break;
        chunks.append(chunk)
    sock.close()
    print((b''.join(chunks)).decode().split('\n')[0])

start = time.time()
get('/foo')
get('/bar')
print('took %.2f second' % (time.time() - start))
