import socket
import time

def get(path):
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setblocking(False)
    try:
        sock.connect(('localhost', 8000))
    except BlockingIOError:
        pass

    request = f'GET {path} HTTP/1.0\r\n\r\n'
    while True:
        try:
            sock.send(request.encode())
            break
        except (BlockingIOError, OSError):
            pass

    chunks = []
    while True:
        try:
            chunk = sock.recv(1000)
            if not chunk:
                break;
            chunks.append(chunk)
        except BlockingIOError:
            print('다른 작업')
    sock.close()
    print((b''.join(chunks)).decode().split('\n')[0])

start = time.time()
get('/foo')
get('/bar')
print('took %.2f second' % (time.time() - start))
