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
 static String ask(java.util.function.BooleanSupplier s){ L.setLength(0); String r; try{ r=""+s.getAsBoolean();}catch(RuntimeException e){r=e.toString();} return r+" | "+L; }
 static Map.Entry<Object,Object> E(Object k,Object v){ return new AbstractMap.SimpleEntry<>(k,v); }
 static Map one(int q,Object v){ Map m=q==0?new TreeMap():new ConcurrentSkipListMap(); m.put("k",v); return m; }
 public static String tree_entryContains(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().contains(E("k",new V("s2")))); }
 public static String tree_entryContainsOther(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().contains(E("k",new V("t2")))); }
 public static String tree_entryContainsSame(){ V v=new V("s1"); Map m=one(0,v); return ask(()->m.entrySet().contains(E("k",v))); }
 public static String tree_entryContainsNullArg(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().contains(E("k",null))); }
 public static String tree_entryContainsString(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().contains(E("k","s2"))); }
 public static String tree_entryContainsMissing(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().contains(E("j",new V("s2")))); }
 public static String tree_entryContainsAll(){ Map m=one(0,new V("s1")); return ask(()->m.entrySet().containsAll(List.of(E("k",new V("s2"))))); }
 public static String tree_entrySetEquals(){ Map m=one(0,new V("s1")); Set o=new HashSet(); o.add(E("k",new V("s2"))); return ask(()->m.entrySet().equals(o)); }
 public static String tree_unmodEntryContains(){ Map m=one(0,new V("s1")); return ask(()->Collections.unmodifiableMap(m).entrySet().contains(E("k",new V("s2")))); }
 public static String tree_unmodEntryContainsAll(){ Map m=one(0,new V("s1")); return ask(()->Collections.unmodifiableMap(m).entrySet().containsAll(List.of(E("k",new V("s2"))))); }
 public static String tree_removeValue(){ Map m=one(0,new V("s1")); return ask(()->m.remove("k",new V("s2"))); }
 public static String tree_replaceValue(){ Map m=one(0,new V("s1")); return ask(()->m.replace("k",new V("s2"),"z")); }
 public static String tree_containsValue(){ Map m=one(0,new V("s1")); return ask(()->m.containsValue(new V("s2"))); }
 public static String skip_entryContains(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().contains(E("k",new V("s2")))); }
 public static String skip_entryContainsOther(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().contains(E("k",new V("t2")))); }
 public static String skip_entryContainsSame(){ V v=new V("s1"); Map m=one(1,v); return ask(()->m.entrySet().contains(E("k",v))); }
 public static String skip_entryContainsNullArg(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().contains(E("k",null))); }
 public static String skip_entryContainsString(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().contains(E("k","s2"))); }
 public static String skip_entryContainsMissing(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().contains(E("j",new V("s2")))); }
 public static String skip_entryContainsAll(){ Map m=one(1,new V("s1")); return ask(()->m.entrySet().containsAll(List.of(E("k",new V("s2"))))); }
 public static String skip_entrySetEquals(){ Map m=one(1,new V("s1")); Set o=new HashSet(); o.add(E("k",new V("s2"))); return ask(()->m.entrySet().equals(o)); }
 public static String skip_unmodEntryContains(){ Map m=one(1,new V("s1")); return ask(()->Collections.unmodifiableMap(m).entrySet().contains(E("k",new V("s2")))); }
 public static String skip_unmodEntryContainsAll(){ Map m=one(1,new V("s1")); return ask(()->Collections.unmodifiableMap(m).entrySet().containsAll(List.of(E("k",new V("s2"))))); }
 public static String skip_removeValue(){ Map m=one(1,new V("s1")); return ask(()->m.remove("k",new V("s2"))); }
 public static String skip_replaceValue(){ Map m=one(1,new V("s1")); return ask(()->m.replace("k",new V("s2"),"z")); }
 public static String skip_containsValue(){ Map m=one(1,new V("s1")); return ask(()->m.containsValue(new V("s2"))); }
 public static String tree_entryContainsNullBoth(){ Map m=one(0,null); return ask(()->m.entrySet().contains(E("k",null))); }
 public static String tree_entryContainsNullStored(){ Map m=one(0,null); return ask(()->m.entrySet().contains(E("k",new V("s2")))); }
  public static void main(String[] a) throws Exception { for (String m : a) { String v; try { v = (String) Equality.class.getMethod(m).invoke(null); } catch (java.lang.reflect.InvocationTargetException e) { v = "EXC " + e.getCause(); } System.out.println(m + "=" + v.replace("\n", "\\n")); } }
}
