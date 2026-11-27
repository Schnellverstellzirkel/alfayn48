import sys
p = sys.argv[1] + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
# the empty cells of a part are exact on the host unless the part holds only some of the children made on the card
rep('''                        None => part.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum() }; let size = (cand + 1).next_power_of_two().max(1 << 16);''',
    '''                        None => part.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum() }; let size = (cand + 1).next_power_of_two().max(1 << 16);
                    // cand is an upper bound when the part holds only some of the children on the card (ce counts them all): the exact
                    // count of empty cells then comes from the scan totals, since ch_insert_c runs one thread per (cell, tile) entry
                    let cexact = match resident { Some((nr, _)) => done + n <= nr || (done <= nr && done + n == all.len()), None => true };''')
rep('''                            cu.launch(&ks[15], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[16], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;''',
    '''                            cu.launch(&ks[15], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[16], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
                            let ne2 = if cexact { ne2 } else { let mut tt = vec![0u32; pn / 1024]; cu.download(dtot2, &mut tt)?; 2 * tt.iter().map(|&x| x as i32).sum::<i32>() };''')
open(p, 'w').write(s); print('exact part count ok')
