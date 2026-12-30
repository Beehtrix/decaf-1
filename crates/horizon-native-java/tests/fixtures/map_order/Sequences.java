import java.util.*; import java.util.concurrent.*;
public class Sequences {
  record K(int h, int id) { public int hashCode(){return h;} public String toString(){return ""+id;} }
  static final float[] LF={0.75f,0.5f,1f,0.25f,2f,3.7f};
  public static void main(String[] a) {
    Random r=new Random(Long.parseLong(a[0])); int count=Integer.parseInt(a[1]); StringBuilder o=new StringBuilder();
    String[] cs={"chm","ht","weak","props"}; List<Object> pin=new ArrayList<>();
    for(int t=0;t<count;t++){ String c=cs[t%4]; int ct=r.nextInt(4); int cap=r.nextInt(70); float lf=LF[r.nextInt(LF.length)]; int conc=1+r.nextInt(40);
      Map<Object,Object> m; String ctor;
      if(ct<2){ ctor="n"; m=switch(c){case "chm"->new ConcurrentHashMap<>();case "ht"->new Hashtable<>();case "weak"->new WeakHashMap<>();default->new Properties();}; }
      else if(ct==2){ ctor="i:"+cap; m=switch(c){case "chm"->new ConcurrentHashMap<>(cap);case "ht"->new Hashtable<>(cap);case "weak"->new WeakHashMap<>(cap);default->new Properties(cap);}; }
      else if(c.equals("props")){ ctor="n"; m=new Properties(); }
      else if(c.equals("chm")&&r.nextBoolean()){ ctor="c:"+cap+":"+lf+":"+conc; m=new ConcurrentHashMap<>(cap,lf,conc); }
      else { ctor="f:"+cap+":"+lf; m=switch(c){case "chm"->new ConcurrentHashMap<>(cap,lf);case "ht"->new Hashtable<>(cap,lf);default->new WeakHashMap<>(cap,lf);}; }
      o.append(c).append(' ').append(ctor).append(' ');
      int n=r.nextInt(5)==0?r.nextInt(120):r.nextInt(25); int mode=r.nextInt(3); int range=mode==0?64:100000;
      List<K> ks=new ArrayList<>(); int id=0; boolean started=false;
      for(int i=0;i<n;i++){ int op=r.nextInt(24);
        if(op<4&&!ks.isEmpty()){ K k=ks.remove(r.nextInt(ks.size())); if(op==0){ Iterator<Object> it=m.keySet().iterator(); while(it.hasNext()) if(it.next()==k){it.remove();break;} } else if(op==1) m.computeIfPresent(k,(x,y)->null); else m.remove(k); o.append("-").append(k.id).append(','); }
        else if(op==4&&r.nextInt(4)==0){ m.clear(); ks.clear(); o.append("x,"); }
        else if(op==5&&r.nextInt(3)==0){ int z=r.nextInt(r.nextInt(3)==0?80:12); Map<Object,Object> src=new LinkedHashMap<>(); o.append("P");
          for(int j=0;j<z;j++){ K k; if(!ks.isEmpty()&&r.nextInt(4)==0) k=ks.get(r.nextInt(ks.size())); else { k=new K(mode==2?r.nextInt():r.nextInt(range),id++); pin.add(k);} if(src.put(k,"v")==null){ o.append(k.id).append(':').append(k.h).append(';'); } }
          m.putAll(src); for(Object k:src.keySet()) if(!ks.contains(k)) ks.add((K)k); o.append(','); }
        else if(op==6&&r.nextInt(3)==0&&!c.equals("props")){ o.append("C,"); m=switch(c){case "chm"->new ConcurrentHashMap<>(m);case "ht"->new Hashtable<>(m);default->new WeakHashMap<>(m);}; }
        else if(op==7&&r.nextInt(3)==0&&(m instanceof Hashtable<?,?> h)){ o.append("L,"); m=(Map<Object,Object>)h.clone(); }
        else { K k=new K(mode==2?r.nextInt():r.nextInt(range),id++); pin.add(k); ks.add(k); char q;
          switch(r.nextInt(5)){ case 0->{m.computeIfAbsent(k,x->"v");q='a';} case 1->{m.merge(k,"v",(x,y)->x);q='m';} case 2->{m.compute(k,(x,y)->"v");q='c';} case 3->{m.putIfAbsent(k,"v");q='i';} default->{m.put(k,"v");q='+';} }
          o.append(q).append(k.id).append(':').append(k.h).append(','); } }
      o.append(" ="); for(Object k:m.keySet()) o.append(k).append(','); o.append('\n'); }
    System.out.print(o); } }
