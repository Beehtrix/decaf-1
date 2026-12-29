Rows about which class Java initializes, and when (review of #760). `L.java` is the part no jar
holds. `java25.txt` is JDK 25's answer to each row, one JVM per row because an initializer runs
once:

    javac --release 21 -d out Probe.java PA.java L.java
    for row in $(cut -d= -f1 java25.txt); do java -cp out demo.Probe $row; done
