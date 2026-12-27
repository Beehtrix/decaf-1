package demo;
import java.lang.reflect.InvocationTargetException;

/** Prints every row of java25.txt. */
public class Main {
  static void row(String name, String text) { System.out.println(name + "=" + text.replace("\\", "\\\\").replace("\n", "\\n")); }
  public static void main(String[] args) throws Exception {
    for (String line : new String(System.in.readAllBytes(), "UTF-8").split("\n")) {
      String[] at = line.split("\\.");
      if (at.length == 3) { row(line, Walks.run(Integer.parseInt(at[1]), Integer.parseInt(at[2]))); continue; }
      try { row(line, (String) Class.forName("demo." + at[0]).getMethod(at[1]).invoke(null)); }
      catch (InvocationTargetException e) { row(line, "EXC " + e.getCause()); }
    }
  }
}
