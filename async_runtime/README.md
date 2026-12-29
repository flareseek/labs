싱글 스레드 기반 비동기 런타임은 이벤트 루프랑 작성한 코드가 동일한 스레드에서 실행됨

햇갈렸던 부분은 내가 작성한 코드와 비동기 코드가 병렬로 실행된다고 착각했었는데 사실은 비동기 런타임이 실행되기 전에 내가 작성한 코드들이 실행 된 후, 비동기 런타임 (이벤트 루프)가 실행된다.

이벤트 루프의 큐에 있는 작업도 병렬로 실행되는것이 아닌, queue에 있는 작업들을 하나씩 처리한다.

비동기 런타임을 이해하려면 3가지 개념을 이해해야 한다.

Future, Generator, Task

Future - 비동기 작업 완료 상태, 결과 및 완료 시 실행 시킬 callback 관리하는 객체. 한번 완료된다면 기존 Future는 재사용 불가함

Generator - 함수 실행을 특정 지점에서 중단하고 함수의 실행 위치랑 상태 등 정보들을 유지시켜서 이후에 해당 지점에서 실행을 이어갈 수 있게 함

Task - Generator와 Future를 이용해서 비동기를 관리함. 
Generator 값을 저장하는 멤버 변수와 Generator를 한단계씩 진행시키는 Step 메서드를 가짐

1. 최초 실행시 Task에 특정 지점에 Future를 반환하는 Generator 객체를 넣어 실행 시킴
2. Task에 등록한 Generator가 실행되면서 yield 전에 Future 객체를 생성
3. 생성된 Future 객체를 이벤트 감지시 넘겨줄 데이터 값에 넣음
4. Future yield
5. Task에서 Future를 받음
6. 받은 Future의 Callback에 Task의 Step 함수를 넣음
7. 등록된 이벤트 감지시 Future를 가져와 resolve (callbacks)를 실행
8. callback에 등록한 Task의 Step이 실행됨
9. Step이 실행되면서 특정 지점에서 멈췄던 Generator를 실행시킴
