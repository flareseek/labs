import socket
import time


def get(path):
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.connect(('localhost', 8000))
    request = f'GET {path} HTTP/1.0\r\n\r\n'
    sock.send(request.encode())

    chunks = []
    while True:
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
