# architecture agent 2026-11-24 (coordinator: a v25 client panicked at fastgpu.rs:976 with RecvError, no cause in the log).
# 1. When the card server thread of a client ends, the client prints its error and exits 3, in place of a panic. The panic
#    (panic = "abort") won the race against the thread's own "gpu server stopped" print, so the cause was lost.
# 2. An allocation on the card that finds no room waits and tries again (G2048_ALLOCWAIT seconds, default 120) in place of
#    ending the server thread at once. Only failures change: the values and the bytes are the same.
import sys
root = sys.argv[1]
def sub(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        n = s.count(old); assert n == 1, (path, n, old[:80]); s = s.replace(old, new)
    open(path, 'w').write(s)
F = f'{root}/src/fastgpu.rs'
sub(F, [
 ("        std::thread::spawn(move || { let w = w; if let Err(e) = serve(w, stages, pats, rx, &ready_tx) { eprintln!(\"gpu server stopped: {e:#}\"); let _ = ready_tx.send(Err(e)); } });\n",
  "        std::thread::spawn(move || { let w = w; if let Err(e) = serve(w, stages, pats, rx, &ready_tx) { let _ = GPU_STOP.set(format!(\"{e:#}\")); eprintln!(\"gpu server stopped: {e:#}\"); let _ = ready_tx.send(Err(e)); } });\n"),
 ("        self.send(kind, boards).recv().unwrap()\n", "        self.send(kind, boards).recv().unwrap_or_else(|_| server_gone(\"a reply\"))\n"),
 ("        self.tx.lock().unwrap().send((kind, boards, rtx)).unwrap();\n", "        if self.tx.lock().unwrap().send((kind, boards, rtx)).is_err() { server_gone(\"a request\") }\n"),
 ("        chan.1.recv().unwrap()\n    }\n", "        chan.1.recv().unwrap_or_else(|_| server_gone(\"a reply of the batcher\"))\n    }\n"),
 ("if let Some((rx, mem)) = wait[h].take() { let v = rx.recv().unwrap(); let mut off = 0;", "if let Some((rx, mem)) = wait[h].take() { let v = rx.recv().unwrap_or_else(|_| server_gone(\"a reply of the flight\")); let mut off = 0;"),
 ("/// G2048_GPUPROF=1: the time of every step of a request,",
  "/// the error that ended the card server thread of this process (architecture agent 2026-11-24), set as serve() returns\n"
  "static GPU_STOP: std::sync::OnceLock<String> = std::sync::OnceLock::new();\n"
  "/// a reply that cannot come: the card server thread of this process has ended. Its pending requests are dropped as it\n"
  "/// returns, before its error is known here, so wait up to 10 s for the error, print it and exit with code 3.\n"
  "#[cold] fn server_gone(what: &str) -> ! { let t = Instant::now(); while GPU_STOP.get().is_none() && t.elapsed() < Duration::from_secs(10) { std::thread::sleep(Duration::from_millis(10)); }\n"
  "    eprintln!(\"--gpuflight: the card server thread of this process stopped, {what} cannot come: {}\", GPU_STOP.get().map_or(\"no error text within 10 s\", |s| s.as_str())); std::process::exit(3) }\n"
  "/// G2048_GPUPROF=1: the time of every step of a request,"),
])
C = f'{root}/src/cuda.rs'
sub(C, [
 ("        let mut p = 0;\n        unsafe { ck((self.mem_alloc)(&mut p, bytes.max(1)), \"alloc\")?; }\n        Ok(p)\n",
  "        // CUDA_ERROR_OUT_OF_MEMORY (2): wait for room and try again, every 0.5 s for up to G2048_ALLOCWAIT seconds (default 120;\n"
  "        // architecture agent 2026-11-24: a client that starts while another one still leaves the card)\n"
  "        let mut p = 0; let t0 = std::time::Instant::now(); let mut said = false;\n"
  "        loop { let r = unsafe { (self.mem_alloc)(&mut p, bytes.max(1)) };\n"
  "            if r == 2 { let lim = std::env::var(\"G2048_ALLOCWAIT\").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(120);\n"
  "                if t0.elapsed().as_secs() < lim { if !said { eprintln!(\"cuda: no room on the card for {bytes} bytes; waiting up to {lim} s\"); said = true; } std::thread::sleep(std::time::Duration::from_millis(500)); continue; } }\n"
  "            if said && r == 0 { eprintln!(\"cuda: {bytes} bytes found room after {:.1} s\", t0.elapsed().as_secs_f64()); }\n"
  "            ck(r, \"alloc\")?; return Ok(p); }\n"),
])
print("patched")
