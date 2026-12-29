package lib;

import java.util.List;
import java.util.Map;

public class Init {
    public static void clear(List<String> list) {
        list.clear();
    }

    public static void clearMap(Map<String, String> map) {
        map.clear();
    }

    public static void put(Map<String, String> map) {
        map.put("k", "v");
    }
}
