# architecture agent 2026-11-26: G2048_ENVUM with G2048_MSTORE (the coordinator's stack of u8m_CD and the envelope veto): the veto asks the
# masked tables through uadv, the same advice the masked-table step uses (the store in place of a table, G2048_UMALT), so it moves above
# the envelope step with msadv. Without a store and without UMALT, uadv is um.advise: the same bytes.
p = "/home/amipo/workspace/Glass-of-water/g2048/src/bin/luck.rs"; s = open(p).read()
i0 = s.index("            let msadv = |ms: &g2048::chainstore::ChainStore, b: u64|"); i1 = s.index("            let uadv = |li: usize, um: &g2048::blku::UMask|")
j = s.index("\n", s.index("_ => ua } } } };", i1)) + 1   # end of the uadv closure (patch_umalt's last line)
block = s[i0:j]; assert block.count("let msadv") == 1 and block.count("let uadv") == 1 and block.rstrip().endswith("_ => ua } } } };"), block[-200:]
s = s[:i0] + s[j:]
e = "            let eh = if infr || loff || tbhit || f12h || am.env { false } else { match envmove(b, sum) { Some(d) => {"
assert s.count(e) == 1; s = s.replace(e, block + e)
v = ".find_map(|(li, um)| um.advise(b, |x| t.mv(b, x).0).map(|m| (li, m))).map_or(false, |(li, m)| !m[d] && (envumt.is_empty() || envumt.contains(&li))) };"
assert s.count(v) == 1; s = s.replace(v, ".find_map(|(li, um)| uadv(li, um).map(|m| (li, m))).map_or(false, |(li, m)| !m[d] && (envumt.is_empty() || envumt.contains(&li))) };")
a = 'if envum { assert!(mstore.is_empty() && blist.is_none() && chainstore.is_none(), "G2048_ENVUM: not with G2048_MSTORE, G2048_BLIST or G2048_CHAINSTORE"); }'
assert s.count(a) == 1; s = s.replace(a, 'if envum { assert!(blist.is_none() && chainstore.is_none(), "G2048_ENVUM: not with G2048_BLIST or G2048_CHAINSTORE"); }   // with G2048_MSTORE since 2026-11-26 (architecture agent): the veto asks uadv')
s = s.replace("srclog code 12. Not with G2048_MSTORE, G2048_BLIST or G2048_CHAINSTORE.", "srclog code 12. Not with G2048_BLIST or G2048_CHAINSTORE; with G2048_MSTORE the store answers for its table (uadv).")
open(p, "w").write(s); print("patched")
