import sys
fs=[open(x).read() for x in sys.argv[1:4]]
def rep(i,old,new):
    assert fs[i].count(old)==1, (i, old[:70], fs[i].count(old)); fs[i]=fs[i].replace(old,new)
rep(0,"""//! Membership is up to the fingerprint: a board outside the store reads a wrong stored value with chance 2^-20 (code 0).""",
"""//! Membership is up to the fingerprint: a board outside the store reads a wrong stored value with chance 2^-(32-b) (2^-20 at b = 12).""")
rep(0,"""#[inline(always)] fn fp20(k: u64) -> u32 { (mix(k ^ 0xa5a5_5a5a_c3c3_3c3c) >> 44) as u32 }""",
"""#[inline(always)] fn fpb(k: u64, bits: u32) -> u32 { (mix(k ^ 0xa5a5_5a5a_c3c3_3c3c) >> (64 - bits)) as u32 }""")
rep(0,"""#[inline(always)] pub fn dq12(c: u32) -> f32 { c as f32 / 4095.0 }""",
"""#[inline(always)] pub fn dq12(c: u32) -> f32 { c as f32 / 4095.0 }
/// the b-bit value code (b = 12 is q12 and dq12)
#[inline(always)] pub fn qb(v: f32, b: u32) -> u32 { (v.clamp(0.0, 1.0) * ((1u32 << b) - 1) as f32).round() as u32 }
#[inline(always)] pub fn dqb(c: u32, b: u32) -> f32 { c as f32 / ((1u32 << b) - 1) as f32 }
/// the value bits of a code (0 for the f32 code)
pub fn code_bits(code: u32) -> u32 { match code { 0 | 12 => 12, 1 => 0, b @ (14 | 16) => b, c => panic!("value code {c}") } }""")
rep(0,"""pub struct Scale { pub present: bool, pub g: u32, pub mph: Mph, pub v12: Vec<u32>,""", """pub struct Scale { pub present: bool, pub g: u32, pub vb: u32, pub mph: Mph, pub v12: Vec<u32>,""")
rep(0,"""        if !self.v12.is_empty() { let s = self.v12[r]; if s >> 12 == fp20(k) { Some(dq12(s & 4095)) } else { None } }""",
"""        if !self.v12.is_empty() { let s = self.v12[r]; let b = self.vb; if s >> b == fpb(k, 32 - b) { Some(dqb(s & ((1 << b) - 1), b)) } else { None } }""")
rep(0,"""    /// scheme 0 Full / 1 Lab; d = Lean's near distance (0 = none); code 0 u12 + fp20, 1 f32 + fp32""", """    /// scheme 0 Full / 1 Lab; d = Lean's near distance (0 = none); code 0 or 12, 14, 16: b-bit values and (32-b)-bit fingerprints; 1: f32 and fp32""")
rep(0,"""        let mut sc = Vec::new();
        for (l, si) in ins.into_iter().enumerate() { let mut s = Scale { present: si.present, g: g0 - l as u32, ..Default::default() };""",
"""        let mut sc = Vec::new(); let vb = code_bits(code);
        for (l, si) in ins.into_iter().enumerate() { let mut s = Scale { present: si.present, g: g0 - l as u32, vb, ..Default::default() };""")
rep(0,"""            if code == 0 { s.v12 = vec![0; keys.len()]; for &(k, v) in &kv { let r = s.mph.find(k).unwrap(); s.v12[r] = fp20(k) << 12 | q12(v); } }""",
"""            if vb > 0 { s.v12 = vec![0; keys.len()]; for &(k, v) in &kv { let r = s.mph.find(k).unwrap(); s.v12[r] = fpb(k, 32 - vb) << vb | qb(v, vb); } }""")
rep(0,"""let v = if code == 0 { dq12(q12(v)) } else { v };""", """let v = if vb > 0 { dqb(qb(v, vb), vb) } else { v };""")
rep(0,"""o.write_all(b"G2048CS1")?;""", """o.write_all(b"G2048CS2")?;""")
rep(0,"""&d[0..8] == b"G2048CS1\"""", """&d[0..8] == b"G2048CS2\"""")
rep(0,"""        let mut sc = Vec::new();
        for _ in 0..ns { let mut s = Scale { present: r32(&mut p) != 0, g: r32(&mut p), ..Default::default() };""",
"""        let mut sc = Vec::new(); let vb = code_bits(code);
        for _ in 0..ns { let mut s = Scale { present: r32(&mut p) != 0, g: r32(&mut p), vb, ..Default::default() };""")
rep(1,""""--code" => { o.code = if a[i + 1] == "f32" { 1 } else { 0 }; i += 1; }""", """"--code" => { o.code = match a[i + 1].as_str() { "f32" => 1, "u12" => 12, "u14" => 14, "u16" => 16, x => panic!("--code {x}") }; i += 1; }""")
rep(1,"""let mut o = Opt { code: 0,""", """let mut o = Opt { code: 12,""")
rep(1,"""            let q: Box<dyn Fn(f32) -> f32> = if st.code == 0 { Box::new(|v: f32| dq12(q12(v))) } else { Box::new(|v: f32| v) };""",
"""            let vb = code_bits(st.code); let q: Box<dyn Fn(f32) -> f32> = if vb > 0 { Box::new(move |v: f32| dqb(qb(v, vb), vb)) } else { Box::new(|v: f32| v) };""")
rep(1,"""//! opts: --code u12|f32 (default u12);""", """//! opts: --code u12|u14|u16|f32 (default u12, data's choice; u14 and u16 keep 18 and 16 fingerprint bits in the same u32);""")
rep(2,"""let path = format!("{pre}_{}.cs", if code == 0 { "u12" } else if quant { "q12x" } else { "f32" });""", """let path = format!("{pre}_{}.cs", if code != 1 { format!("u{}", code_bits(code)) } else if quant { "q12x".into() } else { "f32".into() });""")
rep(2,"""            let (sf32, su12, sq12) = (mk(1, false), mk(0, false), mk(1, true));""", """            let (sf32, su12, sq12) = (mk(1, false), mk(12, false), mk(1, true)); let (_s14, _s16) = (mk(14, false), mk(16, false));""")
for x,c in zip(sys.argv[1:4], fs): open(x,'w').write(c)
print("ok")
