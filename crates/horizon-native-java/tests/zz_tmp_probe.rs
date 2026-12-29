#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::StdHost;

const PROBE: &str = r#"package demo;
import java.util.*;
import java.util.concurrent.*;
public class Probe {
    static PriorityBlockingQueue<Integer> q() {
        PriorityBlockingQueue<Integer> q = new PriorityBlockingQueue<>();
        q.offer(3); q.offer(1); q.offer(2);
        return q;
    }
    public static String each() { StringBuilder b = new StringBuilder(); q().forEach(b::append); return b.toString(); }
    public static String deque() { return new ArrayDeque<>(q()).toString(); }
    public static String copy() { return new ArrayList<>(q()).toString(); }
    public static String text() { return q().toString(); }
}
"#;

#[test]
fn probe() {
    let fixture = javac_fixture::Fixture::build("zz-probe", &[("demo/Probe.java", PROBE)]);
    for name in ["each", "deque", "copy", "text"] {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        println!("PROBE {name} {answer:?} {:?}", host.unknown_host_calls());
    }
}
