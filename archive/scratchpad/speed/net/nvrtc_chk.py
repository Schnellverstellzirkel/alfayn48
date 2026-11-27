# nvrtc_chk.py CRATE (architecture agent, 2026-11-23): the card source of serve() compiled by NVRTC on the CPU only (no card, no
# context), with the live flight's options, so a kernel change is checked before its card slot. Prints the log and the result.
import ctypes, os, re, sys
c = sys.argv[1]; rd = lambda p: open(os.path.join(c, p)).read()
far = re.search(r'pub const FAR_CU: &str = r#"(.*?)"#;', rd('src/repr_far.rs'), re.S).group(1)
src = rd('kernels/td.cu').replace('#include "board.cuh"', rd('kernels/board.cuh')) + far + rd('kernels/fastleaf.cu') + rd('kernels/cardtree.cu')
lib = ctypes.CDLL(os.path.expanduser('~/.local/share/evolution-cuda/venv/lib/python3.12/site-packages/nvidia/cu13/lib/libnvrtc.so.13'))
prog = ctypes.c_void_p(); assert lib.nvrtcCreateProgram(ctypes.byref(prog), src.encode(), b"k.cu", 0, None, None) == 0
pats = ["0123456789ab"] * 1  # placeholder pattern list: only the syntax and the types are checked here
opts = ["--gpu-architecture=sm_89", "-std=c++17", "-default-device", "-DTS=6", "-DNP=8", "-DPATS={" + ",".join(["0"] * 48) + "}", "-DSTAGES=8", "-DLOADW=__ldg",
        "-fmad=false", "-DSUMSPLIT=24576,28672,30720,31744,32256,32512,32768", "-DTIGHT=3", "-DTMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10", "-DMAXLAM=(0.1)", "-DMAXLAMLO=32512ull"] + sys.argv[2:]
arr = (ctypes.c_char_p * len(opts))(*[o.encode() for o in opts]); r = lib.nvrtcCompileProgram(prog, len(opts), arr)
n = ctypes.c_size_t(); lib.nvrtcGetProgramLogSize(prog, ctypes.byref(n)); buf = ctypes.create_string_buffer(n.value); lib.nvrtcGetProgramLog(prog, buf)
log = buf.value.decode(errors='replace'); print("\n".join(l for l in log.splitlines() if 'cardtree' in l or 'error' in l or 'ct_' in l)[:4000]); print("result", r)
