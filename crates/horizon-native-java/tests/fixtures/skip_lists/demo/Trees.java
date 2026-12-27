package demo;
import java.util.*; import java.util.concurrent.*; import java.util.function.*; import java.util.stream.*;
@SuppressWarnings({"unchecked","rawtypes"})
public class Trees {
  static final StringBuilder L=new StringBuilder();
  static final Comparator<Object> BY_LEN=new ByLen();
  static class ByLen implements Comparator<Object>{ public int compare(Object a,Object b){return Integer.compare(((String)a).length(),((String)b).length());} }
  static class K implements Comparable<K>{ final int v; K(int v){this.v=v;} public int compareTo(K o){return Integer.compare(v,o.v);} public String toString(){return "K"+v;} }
  record R(int a,String b) implements Comparable<R>{ public int compareTo(R o){return Integer.compare(a,o.a);} }
  enum E{A,B,C}
  static class Plain{}
  static class Eq{ final String n; Eq(String n){this.n=n;} public boolean equals(Object o){L.append(n).append("=").append(((Eq)o).n).append(";");return ((Eq)o).n.equals(n);} public int hashCode(){return 1;} public String toString(){return n;} }
  static class Sub extends TreeSet<String>{ int n; public boolean add(String s){n++;return super.add(s);} }
  static class SubM extends TreeMap<String,Integer>{ int n; public Integer put(String s,Integer i){n++;return super.put(s,i);} }
  static class SubC extends TreeSet<Integer>{ SubC(){super(Comparator.reverseOrder());} }
  static void f(Map m,int... ks){ for(int k:ks) m.put(k,"v"+k); }
  static String t(Callable<?> c){ try{ return "["+c.call()+"]"; }catch(Throwable e){ String m=e.getMessage(); return "["+e.getClass().getName()+":"+(m!=null&&m.length()>90?m.substring(0,90):m)+"]"; } }
  public static String cmpMap() throws Exception { TreeMap m=new TreeMap(BY_LEN); m.put("ccc",1);m.put("a",2);m.put("bb",3);m.put("zz",4); return m+" "+m.get("xx")+m.floorKey("1234")+m.lowerEntry("12")+(m.comparator()==BY_LEN); }
  public static String cmpSet() throws Exception { TreeSet s=new TreeSet(BY_LEN); s.addAll(List.of("ccc","a","bb","zz")); return s+" "+s.contains("xx")+s.floor("1234")+s.lower("12")+(s.comparator()==BY_LEN); }
  public static String removeKV() throws Exception { TreeMap m=new TreeMap(); m.put("a",new R(1,"q")); return t(()->m.remove("a",new R(2,"q")))+t(()->m.remove("a",new R(1,"q")))+m+t(()->m.remove("a",null))+t(()->m.remove(null,1)); }
  public static String replaceKV() throws Exception { TreeMap m=new TreeMap(); m.put("a",new R(1,"q")); return t(()->m.replace("a",new R(2,"q"),5))+t(()->m.replace("a",new R(1,"q"),6))+m+t(()->m.replace("z",1,2))+t(()->m.replace("a",6,null)); }
  public static String treeRemoveKV() throws Exception { TreeMap m=new TreeMap(); m.put("a",new R(1,"q")); return t(()->m.remove("a",new R(2,"q")))+t(()->m.remove("a",new R(1,"q")))+m+t(()->m.remove("a",null)); }
  public static String treeReplaceKV() throws Exception { TreeMap m=new TreeMap(); m.put("a",new R(1,"q")); return t(()->m.replace("a",new R(2,"q"),5))+t(()->m.replace("a",new R(1,"q"),6))+m+t(()->m.replace("z",1,2))+t(()->m.replace("a",6,null))+m; }
  public static String eqSide() throws Exception { TreeMap m=new TreeMap(); L.setLength(0); m.put("a",new Eq("v")); boolean r=m.remove("a",new Eq("w")); boolean q=m.replace("a",new Eq("w"),new Eq("n")); return r+" "+q+L+m; }
  public static String eqSideTree() throws Exception { TreeMap m=new TreeMap(); L.setLength(0); m.put("a",new Eq("v")); boolean r=m.remove("a",new Eq("w")); boolean q=m.replace("a",new Eq("w"),new Eq("n")); return r+" "+q+L+m; }
  public static String methodRefAdd() throws Exception { TreeSet s=new TreeSet(); List.of("c","a","b").forEach(s::add); TreeMap m=new TreeMap(); Map.of("z",1).forEach(m::put); m.put("a",2); return s+""+m; }
  public static String eqDiffCmp() throws Exception { TreeMap a=new TreeMap(BY_LEN),b=new TreeMap(); a.put("x",1); b.put("y",1); return a.equals(b)+""+b.equals(a); }
  public static String computeRetry() throws Exception { TreeMap m=new TreeMap(); m.put("a",1); int[] n={0}; Object r=m.compute("a",(k,v)->{ if(n[0]++==0) m.put("a",50); return ((Integer)v)+1;}); return r+""+m+n[0]; }
  public static String mergeRetry() throws Exception { TreeMap m=new TreeMap(); m.put("a",1); int[] n={0}; Object r=m.merge("a",1,(k,v)->{ if(n[0]++==0) m.put("a",50); return ((Integer)k)+(Integer)v;}); return r+""+m+n[0]; }
  public static String keyKeptCmp() throws Exception { TreeMap m=new TreeMap(BY_LEN); m.put("aa",1); m.merge("bb",5,(a,b)->(Integer)a+(Integer)b); m.compute("cc",(k,v)->k+""+v); m.computeIfPresent("dd",(k,v)->k+""+v); m.replace("ee","r"); return m.toString(); }
}
