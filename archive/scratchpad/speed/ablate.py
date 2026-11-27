# ablate.py VARIANT: from the snapshot of rails.rs (argument 2) write src/bin/railsx.rs with one component run twice, or with counters
import sys
v=sys.argv[1]; s=open(sys.argv[2]).read()
def rep(old,new,cnt=1):
    global s
    assert s.count(old)==cnt, (old, s.count(old)); s=s.replace(old,new)
BB="std::hint::black_box"
leaf_sp="fn leaf_0(&self, a: Board, skip4: bool) -> f64 { let sp = self.t.spawned(a);"
leaf_mv="let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }\n                let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; best = f64::max(best, self.score4(x[d])); }"
sc="|| self.score4_0(a)) }"
if v=='spawned': rep(leaf_sp, leaf_sp.replace("let sp", BB+"(self.t.spawned("+BB+"(a))); let sp"))
elif v=='mv4': rep(leaf_mv, BB+"(self.t.mv4(&sp, "+BB+"(i), e)); "+leaf_mv)
elif v=='kept': rep(leaf_mv, leaf_mv.replace("if al == 0 { continue; }", BB+"(self.kept("+BB+"(b2), &x)); if al == 0 { continue; }"))
elif v=='score': rep(sc, "|| { "+BB+"(self.score4_0("+BB+"(a))); self.score4_0(a) }) }")
elif v=='cnt':
    rep("static PST:", "static CNT: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];\nfn cnt(i: usize) { CNT[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed); }\nstatic PST:")
    rep(leaf_sp, leaf_sp.replace("let sp", "cnt(0); let sp"))
    rep(leaf_mv, "cnt(1); "+leaf_mv)
    rep(sc, "|| { cnt(2); self.score4_0(a) }) }")
    rep("fn ahead_f_0(&self, a: Board, n: usize) -> f64 { let skip4", "fn ahead_f_0(&self, a: Board, n: usize) -> f64 { if n > 1 { cnt(3); } let skip4")
    rep("let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }\n            let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; best = f64::max(best, self.ahead_f(x[d], n - 1)); }",
        "cnt(4); let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }\n            let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; cnt(5); best = f64::max(best, self.ahead_f(x[d], n - 1)); }")
    rep("fn choose(&self, b: Board) -> Option<usize> {", "fn choose(&self, b: Board) -> Option<usize> { cnt(6);")
    rep("    let n = res.len() as f64; println!(\"rails v{}", "    eprintln!(\"CNT leaf_0 {} b_last {} score4_0 {} inner {} b_inner {} child_lookups {} moves {}\", CNT[0].load(std::sync::atomic::Ordering::Relaxed), CNT[1].load(std::sync::atomic::Ordering::Relaxed), CNT[2].load(std::sync::atomic::Ordering::Relaxed), CNT[3].load(std::sync::atomic::Ordering::Relaxed), CNT[4].load(std::sync::atomic::Ordering::Relaxed), CNT[5].load(std::sync::atomic::Ordering::Relaxed), CNT[6].load(std::sync::atomic::Ordering::Relaxed));\n    let n = res.len() as f64; println!(\"rails v{}")
open('src/bin/railsx.rs','w').write(s)
