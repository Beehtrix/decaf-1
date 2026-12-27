package demo;
import java.util.*; import java.util.concurrent.*;
public class Walks {
  static final class V { final int n,id; V(int id){this.id=id;this.n=id%4;} public boolean equals(Object o){return o instanceof V && ((V)o).n==n;} public int hashCode(){return n;} public String toString(){return "v"+id;} }
  static int x; static int next(int b){ x=x*1103515245+12345; return ((x>>>16)&0x7fff)%b; }
  static ConcurrentSkipListMap<Integer,V> m; static ConcurrentSkipListSet<Integer> s; static V[] pool; static int budget; static StringBuilder b;
  static void mut(int q){ if(budget--<=0) return; int n=next(3); for(int i=0;i<n;i++){ int key=next(5)==0?q:Math.floorMod(q+next(7)-3,14); if(next(2)==0) m.put(key,pool[next(8)]); else m.remove(key);} }
  static void mutS(int q){ if(budget--<=0) return; int n=next(3); for(int i=0;i<n;i++){ int key=next(5)==0?q:Math.floorMod(q+next(7)-3,14); if(next(2)==0) s.add(key); else s.remove(key);} }
  static V out(){ return next(3)==0?null:pool[next(8)]; }
  public static String run(int kind,int seed){ x=seed*7919+kind; pool=new V[8]; for(int i=0;i<8;i++) pool[i]=new V(i); budget=8; b=new StringBuilder(); m=new ConcurrentSkipListMap<>(); s=new ConcurrentSkipListSet<>();
    int n=next(8)+1; for(int i=0;i<n;i++){ int k=next(14); m.put(k,pool[next(8)]); s.add(k);} int k=next(14); Object r=null;
    Iterator<?> it=null;
    switch(kind){
      case 0: m.forEach((a,v)->{b.append(a).append(v).append(',');mut(a);}); break;
      case 1: m.replaceAll((a,v)->{b.append(a).append(v).append(',');mut(a);return pool[next(8)];}); break;
      case 2: s.forEach(a->{b.append(a).append(',');mutS(a);}); break;
      case 3: r=s.removeIf(a->{b.append(a).append(',');mutS(a);return next(2)==0;}); break;
      case 4: r=m.computeIfAbsent(k,a->{b.append(a).append(',');mut(a);return out();}); break;
      case 5: r=m.computeIfPresent(m.firstKey(),(a,v)->{b.append(a).append(v).append(',');mut(a);return out();}); break;
      case 6: r=m.compute(k,(a,v)->{b.append(a).append(v).append(',');mut(a);return out();}); break;
      case 7: r=m.merge(m.lastKey(),pool[3],(a,v)->{b.append(a).append(v).append(',');mut(k);return out();}); break;
      case 8: m.keySet().forEach(a->{b.append(a).append(',');mut(a);}); break;
      case 9: m.values().forEach(a->{b.append(a).append(',');mut(next(14));}); break;
      case 10: m.entrySet().forEach(a->{b.append(a).append(',');mut(a.getKey());}); break;
      case 11: r=m.keySet().removeIf(a->{b.append(a).append(',');mut(a);return next(2)==0;}); break;
      case 12: r=m.values().removeIf(a->{b.append(a).append(',');mut(next(14));return next(2)==0;}); break;
      case 13: r=m.entrySet().removeIf(a->{b.append(a).append(',');mut(a.getKey());return next(2)==0;}); break;
      case 14: for(it=s.iterator();it.hasNext();){ Integer a=(Integer)it.next(); b.append(a).append(','); mutS(a); if(next(3)==0) it.remove(); } break;
      case 15: for(it=m.keySet().iterator();it.hasNext();){ Integer a=(Integer)it.next(); b.append(a).append(','); mut(a); if(next(3)==0) it.remove(); } break;
      case 16: for(it=m.values().iterator();it.hasNext();){ Object a=it.next(); b.append(a).append(','); mut(next(14)); if(next(3)==0) it.remove(); } break;
      case 17: for(it=m.entrySet().iterator();it.hasNext();){ Map.Entry<?,?> a=(Map.Entry<?,?>)it.next(); b.append(a).append(','); mut((Integer)a.getKey()); if(next(3)==0) it.remove(); } break;
      case 18: for(Integer a:Collections.unmodifiableSet(s)){ b.append(a).append(','); mutS(a); } break;
    }
    return b+"|"+r+"|"+m+s; }
}
