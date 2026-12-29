package demo;
import java.util.*;
import java.util.concurrent.*;
import java.math.BigDecimal;

// Views, wrappers, bulk calls and `equals` against sorted collections.
public class Others {
  interface C { Object get() throws Exception; }
  static String t(C c){ try { return String.valueOf(c.get()); } catch (Throwable e) { return e.getClass().getSimpleName(); } }
  static Comparator<String> LEN=(a,b)->Integer.compare(a.length(),b.length());
  static class ByLen implements Comparator<String>{ public int compare(String a,String b){ return a.length()-b.length(); } }
  static ConcurrentSkipListSet<String> set(Comparator<String> c,String... k){ ConcurrentSkipListSet<String> s=c==null?new ConcurrentSkipListSet<>():new ConcurrentSkipListSet<>(c); for(String x:k) s.add(x); return s; }
  static ConcurrentSkipListMap<String,Integer> map(Comparator<String> c,String... k){ ConcurrentSkipListMap<String,Integer> m=c==null?new ConcurrentSkipListMap<>():new ConcurrentSkipListMap<>(c); int i=1; for(String x:k) m.put(x,i++); return m; }
  static TreeMap<String,Integer> tmap(Comparator<String> c,String... k){ TreeMap<String,Integer> m=c==null?new TreeMap<>():new TreeMap<>(c); int i=1; for(String x:k) m.put(x,i++); return m; }
  static TreeSet<String> tset(Comparator<String> c,String... k){ TreeSet<String> s=c==null?new TreeSet<>():new TreeSet<>(c); for(String x:k) s.add(x); return s; }
  static class Mut { final Map<String,Object> m; final String k; Mut(Map<String,Object> m,String k){this.m=m;this.k=k;} @Override public boolean equals(Object o){ m.put(k,"w"); return true; } @Override public int hashCode(){return 1;} }
  static class Peek { final Map<String,Object> m; Peek(Map<String,Object> m){this.m=m;} @Override public boolean equals(Object o){ m.get("b"); m.size(); return true; } @Override public int hashCode(){return 1;} }
  record R(int a){}
  public static String setLenDiff() throws Exception { return t(()->set(LEN,"aa").equals(Set.of("bb"))); }
  public static String setLenBigger() throws Exception { return t(()->set(LEN,"aa").equals(Set.of("aa","bb"))); }
  public static String setLenHash() throws Exception { return t(()->set(LEN,"aa").equals(new HashSet<>(List.of("cc","dd","ee")))); }
  public static String setClsLen() throws Exception { return t(()->set(new ByLen(),"aa").equals(Set.of("aa","bb"))); }
  public static String setNatSame() throws Exception { return t(()->set(null,"a","b").equals(Set.of("b","a")))+t(()->set(null,"a","b").equals(Set.of("a")))+t(()->set(null,"a").equals(Set.of("a","b"))); }
  public static String setNatWrong() throws Exception { return t(()->set(null,"a").equals(Set.of(1)))+t(()->set(null,"a").equals(new HashSet<>(Arrays.asList((String)null))))+t(()->set(null,"a").equals(List.of("a")))+t(()->set(null,"a").equals("a")); }
  public static String setTreeArg() throws Exception { return t(()->set(LEN,"aa").equals(tset(null,"aa","bb")))+t(()->set(null,"a").equals(tset(null,"a")))+t(()->set(null,"a").equals(tset(String.CASE_INSENSITIVE_ORDER,"A"))); }
  public static String keysLenDiff() throws Exception { return t(()->map(LEN,"aa").keySet().equals(Set.of("bb"))); }
  public static String keysLenBigger() throws Exception { return t(()->map(LEN,"aa").keySet().equals(Set.of("aa","bb"))); }
  public static String keysNat() throws Exception { return t(()->map(null,"a","b").keySet().equals(Set.of("a","b")))+t(()->map(null,"a").keySet().equals(Set.of("b")))+t(()->map(null,"a").keySet().equals(Set.of(1))); }
  public static String entriesNat() throws Exception { return t(()->map(null,"a").entrySet().equals(Map.of("a",1).entrySet()))+t(()->map(null,"a").entrySet().equals(Map.of("a",2).entrySet()))+t(()->map(null,"a").entrySet().equals(Set.of("a"))); }
  public static String unSetEq() throws Exception { return t(()->Collections.unmodifiableSet(set(LEN,"aa")).equals(Set.of("aa","bb"))); }
  public static String unKeysEq() throws Exception { return t(()->Collections.unmodifiableSet(map(LEN,"aa").keySet()).equals(Set.of("bb"))); }
  public static String unNatEq() throws Exception { Set<String> u=Collections.unmodifiableSet(map(null,"a").keySet()); return u.equals(Set.of("a"))+""+Set.of("a").equals(u)+u.equals(u)+u.equals(null); }
  public static String unTreeEq() throws Exception { Set<String> u=Collections.unmodifiableSet(tset(null,"a")); Set<String> k=Collections.unmodifiableSet(tmap(null,"a").keySet()); Map<String,Integer> m=Collections.unmodifiableMap(tmap(null,"a")); return u.equals(Set.of("a"))+""+k.equals(Set.of("a"))+m.equals(Map.of("a",1))+u.equals(u)+k.equals(k)+m.equals(m); }
  public static String unSkipSelf() throws Exception { Set<String> u=Collections.unmodifiableSet(map(null,"a").keySet()); Set<Map.Entry<String,Integer>> e=map(null,"a").entrySet(); return u.equals(u)+""+e.equals(e)+e.equals(Map.of("a",1).entrySet()); }
  public static String retWrong() throws Exception { ConcurrentSkipListSet<Integer> s=new ConcurrentSkipListSet<>(); s.add(1); TreeSet<String> o=new TreeSet<>(); o.add("a"); return t(()->s.retainAll(o))+s; }
  public static String retWrongTree() throws Exception { TreeSet<Integer> s=new TreeSet<>(); s.add(1); TreeSet<String> o=new TreeSet<>(); o.add("a"); return t(()->s.retainAll(o))+s; }
  public static String retCi() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a","b"); return t(()->s.retainAll(tset(String.CASE_INSENSITIVE_ORDER,"A")))+s; }
  public static String retCiTree() throws Exception { TreeSet<String> s=tset(null,"a","b"); return t(()->s.retainAll(tset(String.CASE_INSENSITIVE_ORDER,"A")))+s; }
  public static String retLen() throws Exception { TreeSet<String> s=tset(null,"aa","b"); return t(()->s.retainAll(set(LEN,"cc")))+s; }
  public static String retList() throws Exception { ArrayList<String> s=new ArrayList<>(List.of("a","b")); return t(()->s.retainAll(tset(String.CASE_INSENSITIVE_ORDER,"A")))+s; }
  public static String remList() throws Exception { ArrayList<String> s=new ArrayList<>(List.of("a","b")); return t(()->s.removeAll(tset(String.CASE_INSENSITIVE_ORDER,"A")))+s; }
  public static String retListSkip() throws Exception { ArrayList<Object> s=new ArrayList<>(List.of(1)); return t(()->s.retainAll(set(null,"a")))+s; }
  public static String retUnmod() throws Exception { TreeSet<String> s=tset(null,"a","b"); return t(()->s.retainAll(Collections.unmodifiableSet(tset(String.CASE_INSENSITIVE_ORDER,"A"))))+s; }
  public static String retHashSet() throws Exception { HashSet<String> s=new HashSet<>(List.of("a","b")); return t(()->s.retainAll(tset(String.CASE_INSENSITIVE_ORDER,"A")))+new TreeSet<>(s); }
  public static String remSmall() throws Exception { TreeSet<String> s=tset(null,"a"); return t(()->s.removeAll(tset(String.CASE_INSENSITIVE_ORDER,"A","B")))+s; }
  public static String remSmallSkip() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a"); return t(()->s.removeAll(tset(String.CASE_INSENSITIVE_ORDER,"A","B")))+s; }
  public static String retNat() throws Exception { TreeSet<String> s=tset(null,"a","b","c"); return t(()->s.retainAll(tset(null,"b")))+s+t(()->s.retainAll(List.of("b")))+s; }
  public static String mapOfCmp() throws Exception { return t(()->Map.of("A",1).equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->Map.of("A",1).equals(map(String.CASE_INSENSITIVE_ORDER,"a"))); }
  public static String singletonCmp() throws Exception { return t(()->Collections.singletonMap("A",1).equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->Collections.singletonMap("A",1).equals(map(String.CASE_INSENSITIVE_ORDER,"a"))); }
  public static String tableCmp() throws Exception { Hashtable<String,Integer> h=new Hashtable<>(); h.put("A",1); return t(()->h.equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->h.equals(map(String.CASE_INSENSITIVE_ORDER,"a"))); }
  public static String otherCmp() throws Exception { LinkedHashMap<String,Integer> h=new LinkedHashMap<>(); h.put("A",1); WeakHashMap<String,Integer> w=new WeakHashMap<>(h); return t(()->h.equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->w.equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->Collections.unmodifiableMap(h).equals(tmap(String.CASE_INSENSITIVE_ORDER,"a")))+t(()->new ConcurrentHashMap<>(h).equals(tmap(String.CASE_INSENSITIVE_ORDER,"a"))); }
  public static String caOrdered() throws Exception { return t(()->map(null,"a").keySet().containsAll(List.of("x",3)))+t(()->map(null,"a").keySet().containsAll(List.of(3,"x")))+t(()->map(null,"a","b").keySet().containsAll(List.of("a","b")))+t(()->map(null,"a","b").keySet().containsAll(Set.of("a","b"))); }
  public static String valNull() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); return t(()->m.values().contains(null))+t(()->m.values().contains(1))+t(()->m.values().contains(2))+t(()->m.values().containsAll(Arrays.asList(1,null)))+t(()->m.values().containsAll(Arrays.asList(2,null))); }
  public static String valNullEmpty() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null); return t(()->m.values().contains(null))+t(()->m.containsValue(null)); }
  public static String valNullTree() throws Exception { TreeMap<String,Integer> m=tmap(null,"a"); return t(()->m.values().contains(null))+t(()->m.values().contains(1)); }
  public static String entKey() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(LEN,"aa"); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("bb",1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("bb",2)))+t(()->m.entrySet().contains(Map.entry("cc",1)))+t(()->m.entrySet().contains(Map.entry("c",1))); }
  public static String entNull() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(null,1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(3,1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("a",null)))+t(()->m.entrySet().contains(null))+t(()->m.entrySet().contains("a"))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("a",1))); }
  public static String entAll() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(LEN,"aa","b"); return t(()->m.entrySet().containsAll(List.of(Map.entry("cc",1),Map.entry("d",2))))+t(()->m.entrySet().containsAll(List.of(Map.entry("cc",2)))); }
  public static String entEmpty() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(null,1))); }
  public static String entTree() throws Exception { TreeMap<String,Integer> m=tmap(LEN,"aa"); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("bb",1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("bb",2)))+t(()->m.entrySet().contains("x")); }
  public static String entTreeNat() throws Exception { TreeMap<String,Integer> m=tmap(null,"a"); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(null,1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(3,1)))+t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>("a",1))); }
  public static String entHash() throws Exception { HashMap<String,Integer> m=new HashMap<>(); m.put("a",1); return t(()->m.entrySet().contains(new AbstractMap.SimpleEntry<>(null,1)))+t(()->m.entrySet().contains(Map.entry("a",1)))+t(()->m.values().contains(null)); }
  public static String entWalked() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","b"); Map.Entry<String,Integer> e=m.entrySet().iterator().next(); return t(()->m.entrySet().contains(e))+t(()->m.entrySet().contains(m.firstEntry()))+t(()->m.entrySet().contains(m.lowerEntry("b"))); }
  public static String orDef() throws Exception { int[] n={0}; ConcurrentSkipListMap<String,Integer> m=map((a,b)->{n[0]++; return a.compareTo(b);},"b"); n[0]=0; return t(()->m.getOrDefault("a",5))+n[0]+t(()->m.getOrDefault("b",5))+n[0]+t(()->m.getOrDefault("c",5))+n[0]; }
  public static String orDefTree() throws Exception { int[] n={0}; TreeMap<String,Integer> m=tmap((a,b)->{n[0]++; return a.compareTo(b);},"b"); n[0]=0; return t(()->m.getOrDefault("a",5))+n[0]+t(()->m.getOrDefault("b",5))+n[0]+t(()->m.getOrDefault("c",5))+n[0]; }
  public static String orDefPure() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(LEN,"b"); return t(()->m.getOrDefault("aa",5))+t(()->m.getOrDefault("c",5))+t(()->m.getOrDefault(null,5)); }
  public static String countTwo() throws Exception { int[] n={0}; ConcurrentSkipListSet<Integer> s=new ConcurrentSkipListSet<>((a,b)->{n[0]++; return a-b;}); s.add(1); s.add(2); return ""+n[0]; }
  public static String countTree() throws Exception { int[] n={0}; TreeSet<Integer> s=new TreeSet<>((a,b)->{n[0]++; return a-b;}); for(int i=0;i<6;i++) s.add(i); s.contains(3); return ""+n[0]; }
  public static String countSame() throws Exception { int[] n={0}; ConcurrentSkipListSet<Integer> s=new ConcurrentSkipListSet<>((a,b)->{n[0]++; return a-b;}); for(int i=0;i<6;i++) s.add(i); return s.toString()+s.first()+s.size(); }
  public static String quietPure() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(new ByLen(),"a","bbb","cc"); return m+""+m.get("xx")+m.floorKey("1234")+m.ceilingKey(""); }
  public static String quietThen() throws Exception { ConcurrentSkipListSet<String> s=set(Comparator.comparing(String::length).thenComparing(Comparator.reverseOrder()),"a","bbb","cc","b"); return s+""+s.contains("cc")+s.higher("a"); }
  public static String quietKey() throws Exception { record R(int a,String b){} ConcurrentSkipListSet<R> s=new ConcurrentSkipListSet<>(Comparator.comparingInt(R::a).thenComparing(R::b)); s.add(new R(2,"x")); s.add(new R(1,"y")); s.add(new R(1,"a")); return s.toString(); }
  public static String quietComparable() throws Exception { record R(int a) implements Comparable<R>{ public int compareTo(R o){ return Integer.compare(a,o.a);} } ConcurrentSkipListSet<R> s=new ConcurrentSkipListSet<>(); for(int i=5;i>0;i--) s.add(new R(i)); return s+""+s.contains(new R(3)); }
  public static String quietThrow() throws Exception { boolean[] boom={false}; ConcurrentSkipListSet<Integer> s=new ConcurrentSkipListSet<>((a,b)->{ if(boom[0]) throw new IllegalStateException("x"); return a.compareTo(b);}); s.add(3); s.add(1); s.add(2); return s.toString()+s.contains(2); }
  public static String entIdent() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Set<Map.Entry<String,Integer>> es=m.entrySet(); return ""+(es.iterator().next()==es.iterator().next())+es.iterator().next().equals(es.iterator().next()); }
  public static String entIdentInline() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); return ""+(m.entrySet().iterator().next()==m.entrySet().iterator().next()); }
  public static String entIdentUnmod() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Set<Map.Entry<String,Integer>> es=Collections.unmodifiableMap(m).entrySet(); return ""+(es.iterator().next()==es.iterator().next()); }
  public static String entWalk() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); Set<Map.Entry<String,Integer>> es=m.entrySet(); StringBuilder b=new StringBuilder(); Iterator<Map.Entry<String,Integer>> it=es.iterator(); while(it.hasNext()){ var e=it.next(); b.append(e); if(e.getKey().equals("a")){ m.put("b",9); m.put("c",7);} } m.put("a",5); b.append(es.iterator().next()); it=es.iterator(); it.next(); it.remove(); return b+""+m; }
  public static String unKeys() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); Iterator<String> it=Collections.unmodifiableSet(m.keySet()).iterator(); StringBuilder b=new StringBuilder(it.next()); m.put("b",9); while(it.hasNext()) b.append(it.next()); return b+t(()->{it.remove(); return "";}); }
  public static String unKeys2() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); Iterator<String> it=Collections.unmodifiableSet(m.keySet()).iterator(); StringBuilder b=new StringBuilder(it.next()); m.put("e",9); m.put("d",8); while(it.hasNext()) b.append(it.next()); return b.toString(); }
  public static String unSet2() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a","c"); Iterator<String> it=Collections.unmodifiableSet(Collections.unmodifiableSet(s)).iterator(); StringBuilder b=new StringBuilder(it.next()); s.add("e"); while(it.hasNext()) b.append(it.next()); return b+t(()->{it.remove(); return "";}); }
  public static String unDouble() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a","c"); Set<String> u=Collections.unmodifiableSet(Collections.unmodifiableSet(s)); Iterator<String> it=u.iterator(); StringBuilder b=new StringBuilder(it.next()); s.add("b"); while(it.hasNext()) b.append(it.next()); s.add("d"); for(String k:u) b.append(k); return b.toString(); }
  public static String unMapKeys2() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); Iterator<String> it=Collections.unmodifiableMap(m).keySet().iterator(); StringBuilder b=new StringBuilder(it.next()); m.put("e",9); while(it.hasNext()) b.append(it.next()); return b.toString(); }
  public static String unValues2() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); Iterator<Integer> it=Collections.unmodifiableMap(m).values().iterator(); StringBuilder b=new StringBuilder(""+it.next()); m.put("e",9); while(it.hasNext()) b.append(it.next()); return b.toString(); }
  public static String unEntries2() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); var it=Collections.unmodifiableMap(m).entrySet().iterator(); StringBuilder b=new StringBuilder(""+it.next()); m.put("e",9); while(it.hasNext()) b.append(it.next()); return b.toString(); }
  public static String unEach() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a","c"); StringBuilder b=new StringBuilder(); Collections.unmodifiableSet(s).forEach(k->{ b.append(k); s.add("b"); }); return b.toString(); }
  public static String unEachMap() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); StringBuilder b=new StringBuilder(); Collections.unmodifiableMap(m).forEach((k,v)->{ b.append(k).append(v); if(!m.containsKey("b")) m.put("b",9); }); return b.toString(); }
  public static String unEachKeys2() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a","c"); StringBuilder b=new StringBuilder(); Collections.unmodifiableSet(m.keySet()).forEach(k->{ b.append(k); m.put("b",9); }); Collections.unmodifiableMap(m).values().forEach(v->{ b.append(v); m.put("d",4); }); return b.toString(); }
  public static String unEachDeep() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); StringBuilder b=new StringBuilder(); Collections.unmodifiableSet(Collections.unmodifiableSet(m.keySet())).forEach(k->{ b.append(k); if(k.equals("a")) m.put("b",2); if(k.equals("b")) m.put("c",2); }); return b.toString(); }
  public static String unEachEntries() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); StringBuilder b=new StringBuilder(); Collections.unmodifiableMap(m).entrySet().forEach(e->{ b.append(e); if(e.getKey().equals("a")) m.put("b",2); }); return b.toString(); }
  public static String unEachStale() throws Exception { ConcurrentSkipListSet<String> s=set(null,"a"); Set<String> u=Collections.unmodifiableSet(s); s.add("b"); StringBuilder b=new StringBuilder(); u.forEach(b::append); return b+""+u+u.size()+u.contains("b"); }
  public static String unEachNull() throws Exception { ConcurrentSkipListSet<String> s=set(null); return t(()->{ Collections.unmodifiableSet(s).forEach(null); return "";})+t(()->{ Collections.unmodifiableMap(map(null)).forEach(null); return "";}); }
  public static String unContainsCmp() throws Exception { Set<String> u=Collections.unmodifiableSet(set(LEN,"aa")); return t(()->u.contains("bb"))+t(()->Collections.unmodifiableSet(u).contains("cc"))+t(()->u.containsAll(List.of("dd"))); }
  public static String unGet() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Map<String,Integer> u=Collections.unmodifiableMap(m); return t(()->u.get(null))+t(()->u.get(1))+t(()->u.get("a"))+t(()->u.get("b"))+t(()->u.containsKey(null))+t(()->u.containsKey(1))+t(()->u.containsKey("a"))+t(()->u.containsValue(null))+t(()->u.containsValue(1))+t(()->u.getOrDefault(null,3))+t(()->u.getOrDefault("q",3)); }
  public static String unGetCmp() throws Exception { Map<String,Integer> u=Collections.unmodifiableMap(map(LEN,"aa")); return t(()->u.get("bb"))+t(()->u.containsKey("cc"))+t(()->Collections.unmodifiableMap(u).get("dd")); }
  public static String unGetStale() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Map<String,Integer> u=Collections.unmodifiableMap(m); m.put("b",2); return t(()->u.get("b"))+t(()->u.containsKey("b"))+t(()->u.containsValue(2))+u.size()+u; }
  public static String unGetTree() throws Exception { TreeMap<String,Integer> m=tmap(null,"a"); Map<String,Integer> u=Collections.unmodifiableMap(m); m.put("b",null); return t(()->u.get(null))+t(()->u.get(1))+t(()->u.get("b"))+t(()->u.containsKey("b"))+t(()->u.containsValue(null))+t(()->u.getOrDefault("b",7))+t(()->Collections.unmodifiableSet(tset(null,"a")).contains(null)); }
  public static String unViewContains() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Map<String,Integer> u=Collections.unmodifiableMap(m); return t(()->u.keySet().contains(null))+t(()->u.values().contains(null))+t(()->u.entrySet().contains(new AbstractMap.SimpleEntry<>(null,1)))+t(()->u.entrySet().contains(Map.entry("a",1))); }
  public static String unWrite() throws Exception { ConcurrentSkipListMap<String,Integer> m=map(null,"a"); Map<String,Integer> u=Collections.unmodifiableMap(m); return t(()->u.put("z",1))+t(()->u.remove("a"))+t(()->Collections.unmodifiableSet(m.keySet()).remove("a"))+m; }
  public static String unHash() throws Exception { HashMap<String,Integer> h=new HashMap<>(); h.put("a",1); Map<String,Integer> u=Collections.unmodifiableMap(h); h.put("b",2); StringBuilder b=new StringBuilder(); u.forEach((k,v)->b.append(k)); return b+""+t(()->u.get(null))+u.containsKey("b"); }
  public static String unEq() throws Exception { Set<String> u=Collections.unmodifiableSet(set(null,"a")); return u.equals(Set.of("a"))+""+u.equals(u)+u.contains("a")+u.size()+u+Set.of("a").equals(u)+Collections.unmodifiableMap(map(null,"a")).equals(Map.of("a",1)); }
  public static String ifaceMap() throws Exception { ConcurrentNavigableMap<String,Integer> m=map(null,"b","a"); return m.size()+""+m.isEmpty()+m.keySet()+m.values()+m.entrySet()+m.toString()+m.firstKey()+m.get("a")+m.containsKey("b"); }
  public static String ifacePut() throws Exception { ConcurrentNavigableMap<String,Integer> m=map(null,"b"); m.put("a",1); m.remove("b"); Iterator<String> it=m.keySet().iterator(); StringBuilder s=new StringBuilder(); m.forEach((k,v)->s.append(k)); return s+it.next()+m.hashCode()+m.equals(Map.of("a",1)); }
  public static String ifaceHeads() throws Exception { ConcurrentNavigableMap<String,Integer> m=map(null,"b","a"); m.clear(); m.putIfAbsent("q",1); return m+""+m.size(); }
  public static String rmIfValues() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); m.values().removeIf(v->true); return m.keySet().toString(); }
  public static String rmIfValuesKeep() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"z")); m.put("b","x"); m.values().removeIf(v->v.equals("x")); return m.keySet().toString(); }
  public static String computeNull() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); m.compute("a",(k,v)->null); return m.keySet().toString(); }
  public static String computePresentNull() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); m.computeIfPresent("a",(k,v)->null); return m.keySet().toString(); }
  public static String mergeNull() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); m.merge("a","q",(k,v)->null); return m.keySet().toString(); }
  public static String removeKV() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); Mut v=new Mut(m,"b"); m.put("a",v); boolean r=m.remove("a",new Mut(m,"c")); return r+""+m.keySet(); }
  public static String removeKVTree() throws Exception { TreeMap<String,Object> m=new TreeMap<>(); m.put("a",new Mut(m,"b")); boolean r=m.remove("a",new Mut(m,"c")); return r+""+m.keySet(); }
  public static String replaceKVV() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); boolean r=m.replace("a",new Mut(m,"c"),"new"); return r+""+m.keySet()+m.get("a"); }
  public static String replaceKVVTree() throws Exception { TreeMap<String,Object> m=new TreeMap<>(); m.put("a",new Mut(m,"b")); boolean r=m.replace("a",new Mut(m,"c"),"new"); return r+""+m.keySet()+m.get("a"); }
  public static String contValArg() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a","x"); boolean r=m.containsValue(new Mut(m,"b")); return r+""+m.keySet(); }
  public static String contValLive() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a","x"); Object w=new Object(){ @Override public boolean equals(Object o){ if("x".equals(o)) m.put("b","y"); return "y".equals(o);} @Override public int hashCode(){return 1;} }; boolean r=m.containsValue(w); return r+""+m.keySet(); }
  public static String valContains() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a","x"); boolean r=m.values().contains(new Mut(m,"b")); return r+""+m.keySet(); }
  public static String mapEquals() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Mut(m,"b")); boolean r=m.equals(Map.of("a","q")); return r+""+m.keySet(); }
  public static String mapEqualsTree() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a","x"); TreeMap<String,Object> o=new TreeMap<>(); o.put("a",new Mut(m,"b")); boolean r=m.equals(o); return r+""+m.keySet(); }
  public static String quietEq() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new R(1)); m.put("b",new R(2)); return m.remove("a",new R(1))+""+m.replace("b",new R(2),new R(3))+m.containsValue(new R(3))+m+m.merge("b","q",(k,v)->null)+m; }
  public static String readingEq() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); m.put("a",new Peek(m)); m.put("b","x"); return m.remove("a",new Peek(m))+""+m.keySet(); }
  public static String nanOnly() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); Double n=Double.NaN; m.put("a",n); int[] c={0}; m.compute("a",(k,v)->{ if(c[0]++==0) m.put("a",n); return 1;}); return c[0]+" "+m.get("a"); }
  public static String nanPresent() throws Exception { ConcurrentSkipListMap<String,Object> m=new ConcurrentSkipListMap<>(); Object n=Double.NaN; m.put("a",n); int[] c={0}; m.computeIfPresent("a",(k,v)->{ if(c[0]++==0) m.put("a",n); return 1;}); return ""+c[0]; }
  interface Named { String name(); }
  static final class Name implements Named { final String n; Name(String n){this.n=n;} public String name(){ return n; } }
  static class Ticks implements Comparable<Ticks> { static int n; final int v; Ticks(int v){this.v=v;} @Override public int compareTo(Ticks o){ n++; return v-o.v; } }
  static class Src { int get(){ return 0; } }
  static class Noisy extends Src { int n; @Override int get(){ n++; return 0; } }
  static <T> String three(Comparator<T> c,T a,T b,T d,T q){ ConcurrentSkipListSet<T> s=new ConcurrentSkipListSet<>(c); s.add(a); s.add(b); s.add(d); return ""+s.contains(q)+s.size(); }
  static String ticked(Comparator<Ticks> c){ ConcurrentSkipListSet<Ticks> s=c==null?new ConcurrentSkipListSet<>():new ConcurrentSkipListSet<>(c); for(int i=1;i<4;i++) s.add(new Ticks(i)); Ticks.n=0; s.contains(new Ticks(3)); return ""+(Ticks.n>0); }
  public static String quietIface() throws Exception { return three(Comparator.comparing(Named::name),new Name("c"),new Name("a"),new Name("b"),new Name("a")); }
  public static String quietArray() throws Exception { return three((Integer a,Integer b)->{ int[] x={a,b}; return Integer.compare(x[0],x[1]); },3,1,2,2); }
  public static String quietConcat() throws Exception { return three((Integer a,Integer b)->("k"+a).compareTo("k"+b),3,1,2,2); }
  public static String quietCaseInsensitive() throws Exception { return three((String a,String b)->String.CASE_INSENSITIVE_ORDER.compare(a,b),"C","a","b","B"); }
  public static String quietNatural() throws Exception { return three((String a,String b)->Comparator.<String>naturalOrder().compare(a,b),"c","a","b","b"); }
  public static String countNatural() throws Exception { return ticked(Comparator.naturalOrder()); }
  public static String countReverse() throws Exception { return ticked(Collections.reverseOrder()); }
  @SuppressWarnings("unchecked")
  public static String countCast() throws Exception { return ticked((a,b)->((Comparable<Ticks>)a).compareTo(b)); }
  public static String countSelf() throws Exception { return ticked(Comparator.comparing(x->x)); }
  public static String countOverride() throws Exception { Noisy n=new Noisy(); Src src=n; ConcurrentSkipListSet<Integer> s=new ConcurrentSkipListSet<>((a,b)->a-b+src.get()); s.add(1); s.add(2); s.add(3); n.n=0; s.contains(3); return ""+(n.n>0); }
  public static String retDeque() throws Exception { ArrayDeque<String> d=new ArrayDeque<>(List.of("X","y")); return d.retainAll(tset(String.CASE_INSENSITIVE_ORDER,"x"))+""+d; }
  public static String remDeque() throws Exception { ArrayDeque<String> d=new ArrayDeque<>(List.of("X","y")); return d.removeAll(tset(String.CASE_INSENSITIVE_ORDER,"x"))+""+d; }
  public static String contValLater() throws Exception { ConcurrentSkipListMap<Integer,Object> m=new ConcurrentSkipListMap<>(); Object t=new Object(); m.put(1,"x"); m.put(2,t); Object w=new Object(){ @Override public boolean equals(Object o){ m.remove(2); return o==t; } }; return ""+m.containsValue(w); }
  public static String entOrder() throws Exception { StringBuilder log=new StringBuilder(); ConcurrentSkipListMap<String,Integer> m=map(null,"a"); TreeMap<String,Integer> o=tmap(null,"a"); StringBuilder out=new StringBuilder();
    for(Map<String,Integer> map:List.of(m,o)) for(String k:List.of("a","b")){ Map.Entry<String,Integer> e=new Map.Entry<>(){ public String getKey(){ log.append('k'); return k; } public Integer getValue(){ log.append('v'); return 1; } public Integer setValue(Integer v){ return v; } }; log.setLength(0); out.append(map.entrySet().contains(e)).append(log).append(';'); } return out.toString(); }
  static final StringBuilder CALLS=new StringBuilder();
  static final Comparator<String> LOGGED=(a,b)->{ CALLS.append(a).append(b).append(' '); return a.compareTo(b); };
  static ConcurrentSkipListMap<String,Integer> lone(){ ConcurrentSkipListMap<String,Integer> m=map(LOGGED,"b"); CALLS.setLength(0); return m; }
  static String said(Object r){ return r+" | "+CALLS; }
  static String some(Object r){ return r+" "+(CALLS.length()>0); }
  public static String loneGet_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.get("b")); }
  public static String loneContainsKey_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.containsKey("b")); }
  public static String loneGetOrDefault_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.getOrDefault("b",0)); }
  public static String loneKeyContains_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.keySet().contains("b")); }
  public static String loneEntryContains_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.entrySet().contains(Map.entry("b",1))); }
  public static String loneKeyContainsAll_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.keySet().containsAll(List.of("b"))); }
  public static String varyGet_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.get("a")); }
  public static String varyContainsKey_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.containsKey("a")); }
  public static String varyGetOrDefault_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.getOrDefault("a",0)); }
  public static String varyKeyContains_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.keySet().contains("a")); }
  public static String varyEntryContains_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.entrySet().contains(Map.entry("a",1))); }
  public static String varyKeyContainsAll_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.keySet().containsAll(List.of("a"))); }
  public static String loneGet_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.get("c")); }
  public static String loneContainsKey_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.containsKey("c")); }
  public static String loneGetOrDefault_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.getOrDefault("c",0)); }
  public static String loneKeyContains_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.keySet().contains("c")); }
  public static String loneEntryContains_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.entrySet().contains(Map.entry("c",1))); }
  public static String loneKeyContainsAll_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.keySet().containsAll(List.of("c"))); }
  public static String loneComputeIfAbsentPresent() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.computeIfAbsent("b",k->2)); }
  public static String varyComputeIfAbsentNull_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.computeIfAbsent("a",x->null)); }
  public static String loneComputeIfAbsentNull_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.computeIfAbsent("c",x->null)); }
  public static String loneAbove_computeIfPresent() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.computeIfPresent("c",(k,v)->2)); }
  public static String loneAbove_computeNull() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.compute("c",(k,v)->null)); }
  public static String loneAbove_replace() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.replace("c",2)); }
  public static String loneAbove_replaceValue() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.replace("c",1,2)); }
  public static String loneAbove_removeValue() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.remove("c",1)); }
  public static String loneAbove_remove() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.remove("c")); }
  public static String loneAbove_ceiling() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.ceilingKey("c")); }
  public static String loneAbove_floor() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.floorKey("c")); }
  public static String loneAbove_lower() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.lowerKey("c")); }
  public static String loneAbove_higher() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.higherKey("c")); }
  public static String varySetContains() throws Exception { ConcurrentSkipListSet<String> s=new ConcurrentSkipListSet<>(LOGGED); s.add("b"); CALLS.setLength(0); return some(s.contains("a")); }
  public static String loneSetRemoveAbove() throws Exception { ConcurrentSkipListSet<String> s=new ConcurrentSkipListSet<>(LOGGED); s.add("b"); CALLS.setLength(0); return said(s.remove("c")); }
  public static String lonePollFirst() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.pollFirstEntry()); }
  public static String lonePollLast() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return said(m.pollLastEntry()); }
  public static String emptiedPut() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); m.pollFirstEntry(); return said(m.put("c",1)); }
  public static String emptiedGet() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); m.pollFirstEntry(); return said(m.get("c")); }
  public static String varyPut_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.put("b",2)); }
  public static String varyPutIfAbsent_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.putIfAbsent("b",2)); }
  public static String varyPut_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.put("a",2)); }
  public static String varyPutIfAbsent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.putIfAbsent("a",2)); }
  public static String varyPut_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.put("c",2)); }
  public static String varyPutIfAbsent_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.putIfAbsent("c",2)); }
  public static String vary_remove_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.remove("b")); }
  public static String vary_removeValue_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.remove("b",1)); }
  public static String vary_replace_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.replace("b",2)); }
  public static String vary_replaceValue_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.replace("b",9,2)); }
  public static String vary_computeIfPresent_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.computeIfPresent("b",(x,v)->2)); }
  public static String vary_computeNull_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.compute("b",(x,v)->null)); }
  public static String vary_ceiling_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.ceilingKey("b")); }
  public static String vary_floor_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.floorKey("b")); }
  public static String vary_lower_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.lowerKey("b")); }
  public static String vary_higher_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.higherKey("b")); }
  public static String vary_remove_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.remove("a")); }
  public static String vary_removeValue_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.remove("a",1)); }
  public static String vary_replace_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.replace("a",2)); }
  public static String vary_replaceValue_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.replace("a",9,2)); }
  public static String vary_computeIfPresent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.computeIfPresent("a",(x,v)->2)); }
  public static String vary_computeNull_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.compute("a",(x,v)->null)); }
  public static String vary_ceiling_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.ceilingKey("a")); }
  public static String vary_floor_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.floorKey("a")); }
  public static String vary_lower_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.lowerKey("a")); }
  public static String vary_higher_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.higherKey("a")); }
  public static String varyCompute_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.compute("b",(x,v)->2)); }
  public static String varyMerge_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.merge("b",2,Integer::sum)); }
  public static String varyCompute_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.compute("a",(x,v)->2)); }
  public static String varyMerge_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.merge("a",2,Integer::sum)); }
  public static String varyCompute_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.compute("c",(x,v)->2)); }
  public static String varyMerge_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.merge("c",2,Integer::sum)); }
  public static String varyComputeIfAbsent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.computeIfAbsent("a",x->2)); }
  public static String varyComputeIfAbsent_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.computeIfAbsent("c",x->2)); }
  public static String varyPutAll() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); m.putAll(Map.of("b",2)); return some(m.get("b")!=null); }
  public static String varyIteratorRemove() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); Iterator<String> i=m.keySet().iterator(); i.next(); i.remove(); return some(m); }
  public static String varyRemoveIf() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.keySet().removeIf(k->true)); }
  public static String varyValuesRemoveIf() throws Exception { ConcurrentSkipListMap<String,Integer> m=lone(); return some(m.values().removeIf(v->true)); }
  public static String varySetAdd() throws Exception { ConcurrentSkipListSet<String> s=new ConcurrentSkipListSet<>(LOGGED); s.add("b"); CALLS.setLength(0); return some(s.add("b")); }
  public static String varySetRemove() throws Exception { ConcurrentSkipListSet<String> s=new ConcurrentSkipListSet<>(LOGGED); s.add("b"); CALLS.setLength(0); return some(s.remove("b")); }
  public static String varySetRetainAll() throws Exception { ConcurrentSkipListSet<String> s=new ConcurrentSkipListSet<>(LOGGED); s.add("b"); CALLS.setLength(0); return some(s.retainAll(List.of())); }
  public static String varyCopyPollFirst() throws Exception { ConcurrentSkipListMap<String,Integer> m=new ConcurrentSkipListMap<String,Integer>(tmap(LOGGED,"b","d")); CALLS.setLength(0); m.pollFirstEntry(); return ""+m; }
  public static String varyCopyPollLast() throws Exception { ConcurrentSkipListMap<String,Integer> m=new ConcurrentSkipListMap<String,Integer>(tmap(LOGGED,"b","d")); CALLS.setLength(0); m.pollLastEntry(); return ""+m; }
  static ConcurrentSkipListMap<String,Integer> copy(String... k){ ConcurrentSkipListMap<String,Integer> m=new ConcurrentSkipListMap<String,Integer>(tmap(LOGGED,k)); CALLS.setLength(0); return m; }
  public static String copyGet_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.get("a")); }
  public static String copyGet_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.get("b")); }
  public static String copyGet_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.get("c")); }
  public static String copyContainsKey_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.containsKey("a")); }
  public static String copyContainsKey_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.containsKey("b")); }
  public static String copyContainsKey_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.containsKey("c")); }
  public static String copyPutIfAbsent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.putIfAbsent("a",5)); }
  public static String copyPutIfAbsent_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.putIfAbsent("b",5)); }
  public static String copyPutIfAbsent_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.putIfAbsent("c",5)); }
  public static String copyPut_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.put("a",5)); }
  public static String copyPut_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.put("b",5)); }
  public static String copyPut_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.put("c",5)); }
  public static String copyRemove_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("a")); }
  public static String copyRemove_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("b")); }
  public static String copyRemove_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("c")); }
  public static String copyRemove2_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("a",9)); }
  public static String copyRemove2_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("b",9)); }
  public static String copyRemove2_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("c",9)); }
  public static String copyReplace_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("a",3)); }
  public static String copyReplace_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("b",3)); }
  public static String copyReplace_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("c",3)); }
  public static String copyReplace3_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("a",1,3)); }
  public static String copyReplace3_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("b",1,3)); }
  public static String copyReplace3_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.replace("c",1,3)); }
  public static String copyComputeIfAbsent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfAbsent("a",x->7)); }
  public static String copyComputeIfAbsent_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfAbsent("b",x->7)); }
  public static String copyComputeIfAbsent_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfAbsent("c",x->7)); }
  public static String copyComputeIfPresent_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("a",(x,v)->7)); }
  public static String copyComputeIfPresent_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("b",(x,v)->7)); }
  public static String copyComputeIfPresent_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("c",(x,v)->7)); }
  public static String copyCompute_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("a",(x,v)->7)); }
  public static String copyCompute_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("b",(x,v)->7)); }
  public static String copyCompute_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("c",(x,v)->7)); }
  public static String copyMerge_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("a",7,Integer::sum)); }
  public static String copyMerge_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("b",7,Integer::sum)); }
  public static String copyMerge_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("c",7,Integer::sum)); }
  public static String copyCeiling_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingKey("a")); }
  public static String copyCeiling_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingKey("b")); }
  public static String copyCeiling_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingKey("c")); }
  public static String copyFloor_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.floorKey("a")); }
  public static String copyFloor_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.floorKey("b")); }
  public static String copyFloor_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.floorKey("c")); }
  public static String copyHigher_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.higherKey("a")); }
  public static String copyHigher_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.higherKey("b")); }
  public static String copyHigher_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.higherKey("c")); }
  public static String copyLower_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.lowerKey("a")); }
  public static String copyLower_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.lowerKey("b")); }
  public static String copyLower_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.lowerKey("c")); }
  public static String copyEntryContains_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.entrySet().contains(Map.entry("a",1))); }
  public static String copyEntryContains_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.entrySet().contains(Map.entry("b",1))); }
  public static String copyEntryContains_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.entrySet().contains(Map.entry("c",1))); }
  public static String copyGetOrDefault_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.getOrDefault("a",0)); }
  public static String copyGetOrDefault_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.getOrDefault("b",0)); }
  public static String copyGetOrDefault_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.getOrDefault("c",0)); }
  public static String copyKeyContains_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().contains("a")); }
  public static String copyKeyContains_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().contains("b")); }
  public static String copyKeyContains_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().contains("c")); }
  public static String copyCeilingEntry_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingEntry("a")); }
  public static String copyCeilingEntry_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingEntry("b")); }
  public static String copyCeilingEntry_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.ceilingEntry("c")); }
  public static String copyComputeNull_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("a",(x,v)->null)); }
  public static String copyComputeNull_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("b",(x,v)->null)); }
  public static String copyComputeNull_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.compute("c",(x,v)->null)); }
  public static String copyMergeNull_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("a",7,(x,v)->null)); }
  public static String copyMergeNull_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("b",7,(x,v)->null)); }
  public static String copyMergeNull_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.merge("c",7,(x,v)->null)); }
  public static String copyComputeIfPresentNull_a() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("a",(x,v)->null)); }
  public static String copyComputeIfPresentNull_b() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("b",(x,v)->null)); }
  public static String copyComputeIfPresentNull_c() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.computeIfPresent("c",(x,v)->null)); }
  public static String copyPollFirst1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.pollFirstEntry()); }
  public static String copyPollLast1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.pollLastEntry()); }
  public static String copyFirstKey1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.firstKey()+m.lastKey()); }
  public static String copyContainsAll1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().containsAll(List.of("b","b"))); }
  public static String copyRemoveAll1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().removeAll(List.of("a","b"))); }
  public static String copyPutAll1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(plain(m,Map.of("c",2))+m.size()); }
  public static String copyEquals1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.equals(Map.of("b",1))); }
  public static String copyRemoveIf1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.values().removeIf(v->true)); }
  public static String copyEntryRemoveIf1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.entrySet().removeIf(e->true)); }
  public static String copyKeyRemoveIf1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().removeIf(k->true)); }
  public static String copyIterRemove1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.keySet().retainAll(List.of())); }
  public static String copyRemovePutGet1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); return said(m.remove("b")+""+m.put("c",2)+m.get("c")); }
  public static String copyPutThenGet1() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b"); m.put("c",2); CALLS.setLength(0); m.get("a"); return ""+m; }
  public static String copyPollFirst2() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d"); return said(m.pollFirstEntry()+" "+m); }
  public static String copyPollLast2() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d"); return said(m.pollLastEntry()+" "+m.size()); }
  public static String copyPollFirst3() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f"); return said(m.pollFirstEntry()+" "+m); }
  public static String copyPollLast3() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f"); return said(m.pollLastEntry()+" "+m.size()); }
  public static String copyPollFirst4() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f","h"); return said(m.pollFirstEntry()+" "+m); }
  public static String copyPollLast4() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f","h"); return said(m.pollLastEntry()+" "+m.size()); }
  public static String copyPollBoth3() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f"); return said(m.pollFirstEntry()+" "+m.pollLastEntry()+" "+m.pollFirstEntry()+" "+m.pollLastEntry()); }
  public static String copyPollAfterLast4() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d","f","h"); return said(m.pollLastEntry()+" "+m.pollFirstEntry()+" "+m.pollLastEntry()+" "+m.pollFirstEntry()); }
  public static String copyPutThenPoll2() throws Exception { ConcurrentSkipListMap<String,Integer> m=copy("b","d"); m.put("z",1); CALLS.setLength(0); m.pollFirstEntry(); return ""+m; }
  static <K,V> String plain(Map<K,V> m, Map<K,V> from){ m.putAll(from); return ""; }
}
