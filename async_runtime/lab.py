import socket
import time
from selectors import EVENT_READ, EVENT_WRITE, DefaultSelector


class Task:
    def __init__(self, coroutine):
        self._coroutine = coroutine
        self.step()

    def step(self):
        try:
            future = next(self._coroutine)
        except StopIteration:
            return
        future.add_done_callback(self.step)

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
    selector.register(sock.fileno(), EVENT_WRITE, data=future)
    yield future
    selector.unregister(sock.fileno())

    # 1. 빈 future 객체 만들어서 write event 발생시 사용할 data에 넣음
    # 2. 해당 future yield
    # 3. Task에서 future 받아옴
    # 4. 그 future의 callback에 다음 step에 대한 정보 넣음
    # 5. 이벤트 발생시 이벤트 루프가 감지해서 future의 callback 실행 (resolve)
    # 6. 이 지점부터 다시 시작

    request = f'GET {path} HTTP/1.0\r\n\r\n'
    sock.send(request.encode())
    chunks = []
    while True:
        future = Future()
        selector.register(sock.fileno(), EVENT_READ, data=future)
        yield future
        selector.unregister(sock.fileno())

        chunk = sock.recv(1000)
        if chunk:
            chunks.append(chunk)
        else:
            sock.close()
            print((b''.join(chunks)).decode().split('\n')[0])
            return

start = time.time()
Task(get('/foo'))
Task(get('/bar'))

while selector.get_map():
    for event, _ in selector.select():
        future = event.data
        future.resolve()

print('took %.2f second' % (time.time() - start))
