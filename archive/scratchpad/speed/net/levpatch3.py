import sys
p = sys.argv[1] + '/src/fastgpu.rs'
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:100]
    s = s.replace(old, new)
rep('thread_local! { static WBUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) }; }',
    '''thread_local! { static WBUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    // the leaf filter of bit 4, one per worker thread (a per-game filter is cold after the switch: 1,024 games of 24 KB) and the
    // number of the walk that owns its entries
    static LF: RefCell<(Vec<(u64, u64, u32)>, u32)> = const { RefCell::new((Vec::new(), 0)) }; }''')
rep('''        if lfon { if tb.lf.len() != 1 << lfb { tb.lf = vec![(0, 0, 0); 1 << lfb]; tb.lft = 0; } tb.lft = tb.lft.wrapping_add(1); if tb.lft == 0 { for x in tb.lf.iter_mut() { x.2 = 0; } tb.lft = 1; } }
        let lft = tb.lft;''', '''        let (mut lfv, lft) = if lfon { LF.with(|l| { let mut l = l.borrow_mut(); if l.0.len() != 1 << lfb { l.0 = vec![(0, 0, 0); 1 << lfb]; l.1 = 0; }
            l.1 = l.1.wrapping_add(1); if l.1 == 0 { for x in l.0.iter_mut() { x.2 = 0; } l.1 = 1; } let t = l.1; (std::mem::take(&mut l.0), t) }) } else { (Vec::new(), 0) };''')
rep('if lfon { unsafe { *tb.lf.get_unchecked_mut(lfh(a)) = (a, r, lft); } }', 'if lfon { unsafe { *lfv.get_unchecked_mut(lfh(a)) = (a, r, lft); } }')
rep('let e = unsafe { tb.lf.get_unchecked(lfh(x4[q])) };', 'let e = unsafe { lfv.get_unchecked(lfh(x4[q])) };')
rep('''        let np = (pending.len() - p0) / 2;''', '''        if lfon { LF.with(|l| l.borrow_mut().0 = lfv); }
        let np = (pending.len() - p0) / 2;''')
open(p, 'w').write(s); print('lf per thread ok')
