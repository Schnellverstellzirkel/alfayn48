# architecture agent 2026-11-25 (data's request 05:40): G2048_CSFRINGE=PATH, a second chain store read for values only (boards below the
# cut: a child the main store does not hold reads its value there); it never answers a decision (held() reads the main store only)
import sys
root = sys.argv[1]
def sub(p, pairs):
    s = open(p).read()
    for a, b, n in pairs:
        assert s.count(a) == n, (p, a[:70], s.count(a)); s = s.replace(a, b)
    open(p, "w").write(s)
sub(f"{root}/src/chainstore.rs", [
 ("""    pub fn moves2(&self, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) {
""", """    pub fn moves2(&self, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) { self.moves2x(None, b, l0, mv) }
    /// moves2 with a second store fr read for values only (data's fringe, boards below the cut) on a child this store has no value for
    pub fn moves2x(&self, fr: Option<&ChainStore>, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) {
""", 1),
 ("""if let Some(v) = self.leaf_found(a | tile << (4 * i), l0) {""",
  """let c = a | tile << (4 * i); if let Some(v) = self.leaf_found(c, l0).or_else(|| fr.and_then(|f| f.leaf_found(c, l0))) {""", 1)])
sub(f"{root}/src/bin/luck.rs", [
 ("""    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""",
  """    // G2048_CSFRINGE=PATH (data's request, 2026-11-25): a second chain store read for values only, on a child the store above has no value
    // for (boards below the cut); it never answers a decision, since held() reads the store above only
    let csfringe: Option<g2048::chainstore::ChainStore> = std::env::var("G2048_CSFRINGE").ok().map(|p| { let f = g2048::chainstore::ChainStore::load(&p).unwrap();
        let (h, bg, n) = f.bytes(); println!("luck | G2048_CSFRINGE {p}: {n} boards, {h} bytes of hash and values, {bg} of bags, read for values only"); f });
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""", 1),
 ("""cs.moves2(b, 0, |x, d| t.mv(x, d).0)""", """cs.moves2x(csfringe.as_ref(), b, 0, |x, d| t.mv(x, d).0)""", 2)])
print("patched")
