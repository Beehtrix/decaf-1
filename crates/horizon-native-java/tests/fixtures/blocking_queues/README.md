# The bounded and concurrent queues

`java25.txt` is raw output of JDK 25. From this directory:

```sh
javac --release 21 -d /tmp/blocking_queues demo/Probe.java
java -cp /tmp/blocking_queues demo.Probe $(grep -oP 'public static String \K\w+(?=\(\))' demo/Probe.java) > java25.txt
```

Each row is one method of `demo/Probe.java`. `every()` runs a row on `ArrayBlockingQueue`,
`LinkedBlockingQueue`, `LinkedBlockingDeque`, `ConcurrentLinkedQueue` and `ConcurrentLinkedDeque`;
`bounded(n)` on the first three. A `counted` row waits, calls a method that a subclass overrides
from inside the JDK's own code, or changes a queue where the answer is not modelled: Java's answer is recorded, and the runtime must count the call.
