import sys
p = sys.argv[1]; s = open(p).read()
old = """    let dw = cu.alloc(w.1 * 4)?;
    let ws = unsafe { std::slice::from_raw_parts(w.0, w.1) };
    if w.2 >= 63 { cu.upload(dw, ws)?; } else {"""
new = """    let ws = unsafe { std::slice::from_raw_parts(w.0, w.1) };
    // G2048_GPUW=HANDLE (data agent, src/repr_gpushare.rs, off by default): the weights are a copy on the card that a
    // server process holds for several players (CUDA IPC), checked against the network bit for bit, so no upload here
    let shared = crate::repr_gpushare::shared_weights(&cu, ws, w.2)?;
    let dw = match shared { Some(p) => p, None => cu.alloc(w.1 * 4)? };
    if shared.is_some() {} else if w.2 >= 63 { cu.upload(dw, ws)?; } else {"""
assert s.count(old) == 1; s = s.replace(old, new); open(p, 'w').write(s); print("patched", p)
