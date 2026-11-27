# data agent: G2048_TDCOMPACT / G2048_TDCOW and coded traces in tdtrace.rs (applied to a copy of the live file)
import sys
p=sys.argv[1]; s=open(p).read()
def R(a,b,n=1):
    global s
    assert s.count(a)==n, (s.count(a), a[:70]); s=s.replace(a,b)
R('''        let w: Vec<u64> = { let raw = std::fs::read(f).expect("trace"); raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() };''',
'''        let w: Vec<u64> = g2048::repr_trace::read_any(f);   // raw words, or a coded copy (G2048RT1/RT2) word for word (data agent)''')
R('''    let mut net = if epochs == 0''', '''    // data agent, 2026-11-21: G2048_TDCOMPACT=1 keeps the trained slots in a compact array (src/repr_tdw.rs) over the shared
    // mapping; G2048_TDCOW=1 trains the shared mapping (MAP_PRIVATE) in place, so only the pages that updates write become
    // private. Both give the bytes of the dense run (one thread: same OUT md5).
    let compact = std::env::var("G2048_TDCOMPACT").map_or(false, |v| v == "1");
    let cow = std::env::var("G2048_TDCOW").map_or(false, |v| v == "1");
    let mut net = if compact || cow { Net::from_weights(W::load_tables(path, tl, &load_t), arch) } else if epochs == 0''')
R('''    let (held, train): (Vec<usize>, Vec<usize>) = (0..recs.len()).partition(|&i| recs[i].3);''',
'''    let (held, train): (Vec<usize>, Vec<usize>) = (0..recs.len()).partition(|&i| recs[i].3);
    let wp = net.w.as_mut_ptr() as usize;
    let cw = if compact { let c = g2048::repr_tdw::TdW::build(&net, &train_t, train.iter().map(|&i| recs[i].0));
        println!("tdtrace | compact weights: {} slots updated, {:.0} MB | {:.0} s", c.len(), c.bytes() as f64 / 1e6, t0.elapsed().as_secs_f64()); Some(c) } else { None };
    let vv = |x: u64| -> f32 { match &cw { Some(c) => c.v(x), None => net.v(x) } };''')
n=s.count('net.v('); R('net.v(', 'vv(', n)
R('''let vv = |x: u64| -> f32 { match &cw { Some(c) => c.v(x), None => vv(x) } };''', '''let vv = |x: u64| -> f32 { match &cw { Some(c) => c.v(x), None => net.v(x) } };''')
R('''    let np = net.pats.len(); let sh = net.sh;
    let wp = net.w.as_mut_ptr() as usize;''', '''    let np = net.pats.len(); let sh = net.sh;''')
R('''                let y = if x1 == 0 { 0.0 } else { r as f32 + nr.v(x1) };
                let base = nr.stage_base(x);
                let step = eta * (y - nr.v(x)) / (8 * np) as f32;''',
'''                let y = if x1 == 0 { 0.0 } else { r as f32 + vv(x1) };
                let step = eta * (y - vv(x)) / (8 * np) as f32;
                if let Some(c) = &cw { c.update(x, step); continue; }
                let base = nr.stage_base(x);''')
R('''    if epochs == 0 { println!("tdtrace | 0 epochs: no file written | {:.0} s", t0.elapsed().as_secs_f64()); return; }''',
'''    if epochs == 0 { println!("tdtrace | 0 epochs: no file written | {:.0} s", t0.elapsed().as_secs_f64()); return; }
    if let Some(c) = &cw { c.write_out(path, out); println!("tdtrace | wrote {out} (tables {train_t:?}: the updated slots rewritten, the rest copied) | {:.0} s", t0.elapsed().as_secs_f64()); return; }''')
open(p,'w').write(s)
