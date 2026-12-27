package demo;
import java.util.*; import java.util.concurrent.*;
public class Equality { static StringBuilder L=new StringBuilder();
 static class V{ String n; V(String n){this.n=n;} public boolean equals(Object o){L.append(n+"~"+o+" ");return o instanceof V && ((V)o).n.charAt(0)==n.charAt(0);} public int hashCode(){return 1;} public String toString(){return n;} }
 static class M extends AbstractMap<Object,Object>{ Map<Object,Object> d; M(Map<Object,Object> d){this.d=d;} public Set<Entry<Object,Object>> entrySet(){L.append("ES ");return d.entrySet();} public Object get(Object k){L.append("get"+k+" ");return d.get(k);} public boolean containsKey(Object k){L.append("ck"+k+" ");return d.containsKey(k);} public int size(){L.append("size ");return d.size();} }
 static void f(Map m,String s,Object... k){ for(Object o:k) m.put(o,new V(o.toString().substring(0,1)+s)); }
 static String t(Map a, Map b){ L.setLength(0); String r; try{ r=""+a.equals(b);}catch(RuntimeException e){r=e.toString();} return r+" | "+L; }
 static Map N(int q,Comparator c,String s,Object... k){ Map m=q==0?new TreeMap(c):q==1?new ConcurrentSkipListMap(c):new HashMap(); f(m,s,k); return m; }
 static final Comparator LEN=(a,b)->((String)a).length()-((String)b).length();
 public static String tree_same(){ return t(N(0,null,"1","a","bb"),N(0,null,"2","a","bb")); }
 public static String tree_longer(){ return t(N(0,null,"1","a","bb"),N(0,null,"3","a","bb","ccc")); }
 public static String tree_shorter(){ return t(N(0,null,"3","a","bb","ccc"),N(0,null,"1","a","bb")); }
 public static String tree_keys(){ return t(N(0,null,"1","a","bb"),N(0,null,"4","a","bc")); }
 public static String tree_lenA(){ return t(N(0,LEN,"5","x","yy"),N(0,null,"1","a","bb")); }
 public static String tree_aLen(){ return t(N(0,null,"1","a","bb"),N(0,LEN,"5","x","yy")); }
 public static String tree_lenLen(){ return t(N(0,LEN,"5","a1","b"),N(0,LEN,"6","a2","b")); }
 public static String tree_lenKeys(){ return t(N(0,null,"1","a","bb"),N(0,LEN,"6","a","bb")); }
 public static String tree_rev(){ return t(N(0,Comparator.reverseOrder(),"7","a","bb"),N(0,null,"1","a","bb")); }
 public static String tree_rev2(){ return t(N(0,null,"1","a","bb"),N(0,Comparator.reverseOrder(),"7","a","bb")); }
 public static String tree_ints(){ return t(N(0,null,"1","a","bb"),N(0,null,"8",1,2)); }
 public static String tree_hash(){ return t(N(0,null,"1","a","bb"),N(2,null,"8","a","bb")); }
 public static String tree_fromHash(){ return t(N(2,null,"8","a","bb"),N(0,LEN,"9","a","bb")); }
 public static String tree_fromHashKeys(){ return t(N(2,null,"8","a"),N(0,LEN,"a","x")); }
 public static String tree_cross(){ return t(N(0,null,"1","a"),N(1-0,null,"2","a")); }
 public static String tree_crossLen(){ return t(N(0,LEN,"1","a"),N(1-0,LEN,"2","a")); }
 public static String tree_empty(){ return t(N(0,LEN,""),Map.of()); }
 public static String tree_listValues(){ return t(N(0,LEN,""),N(0,null,"")); }
 public static String skip_same(){ return t(N(1,null,"1","a","bb"),N(1,null,"2","a","bb")); }
 public static String skip_longer(){ return t(N(1,null,"1","a","bb"),N(1,null,"3","a","bb","ccc")); }
 public static String skip_shorter(){ return t(N(1,null,"3","a","bb","ccc"),N(1,null,"1","a","bb")); }
 public static String skip_keys(){ return t(N(1,null,"1","a","bb"),N(1,null,"4","a","bc")); }
 public static String skip_lenA(){ return t(N(1,LEN,"5","x","yy"),N(1,null,"1","a","bb")); }
 public static String skip_aLen(){ return t(N(1,null,"1","a","bb"),N(1,LEN,"5","x","yy")); }
 public static String skip_lenLen(){ return t(N(1,LEN,"5","a1","b"),N(1,LEN,"6","a2","b")); }
 public static String skip_lenKeys(){ return t(N(1,null,"1","a","bb"),N(1,LEN,"6","a","bb")); }
 public static String skip_rev(){ return t(N(1,Comparator.reverseOrder(),"7","a","bb"),N(1,null,"1","a","bb")); }
 public static String skip_rev2(){ return t(N(1,null,"1","a","bb"),N(1,Comparator.reverseOrder(),"7","a","bb")); }
 public static String skip_ints(){ return t(N(1,null,"1","a","bb"),N(1,null,"8",1,2)); }
 public static String skip_hash(){ return t(N(1,null,"1","a","bb"),N(2,null,"8","a","bb")); }
 public static String skip_fromHash(){ return t(N(2,null,"8","a","bb"),N(1,LEN,"9","a","bb")); }
 public static String skip_fromHashKeys(){ return t(N(2,null,"8","a"),N(1,LEN,"a","x")); }
 public static String skip_cross(){ return t(N(1,null,"1","a"),N(1-1,null,"2","a")); }
 public static String skip_crossLen(){ return t(N(1,LEN,"1","a"),N(1-1,LEN,"2","a")); }
 public static String skip_empty(){ return t(N(1,LEN,""),Map.of()); }
 public static String skip_listValues(){ return t(N(1,LEN,""),N(1,null,"")); }
  public static void main(String[] a) throws Exception { for (String m : a) { String v; try { v = (String) Equality.class.getMethod(m).invoke(null); } catch (java.lang.reflect.InvocationTargetException e) { v = "EXC " + e.getCause(); } System.out.println(m + "=" + v.replace("\n", "\\n")); } }
}
