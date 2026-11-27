#!/usr/bin/env python3
"""nvrtc_check.py CRATE [OPTION..]: compile the flight's kernel source with nvrtc on the CPU (no GPU, no context): syntax and types only"""
import ctypes, sys, os, glob
crate = sys.argv[1]; opts = sys.argv[2:]
d = os.path.expanduser('~/.local/share/evolution-cuda/venv/lib/python3.12/site-packages/nvidia/cu13/lib')
for b in glob.glob(d + '/libnvrtc-builtins.so.*'): ctypes.CDLL(b, mode=ctypes.RTLD_GLOBAL)
nv = ctypes.CDLL(d + '/libnvrtc.so.13')
src = open(crate + '/kernels/td.cu').read().replace('#include "board.cuh"', open(crate + '/kernels/board.cuh').read()) + open(crate + '/kernels/fastleaf.cu').read() + open(crate + '/kernels/valbench.cu').read()
prog = ctypes.c_void_p()
assert nv.nvrtcCreateProgram(ctypes.byref(prog), src.encode(), b'k.cu', 0, None, None) == 0
arr = (ctypes.c_char_p * len(opts))(*[o.encode() for o in opts])
rc = nv.nvrtcCompileProgram(prog, len(opts), arr)
n = ctypes.c_size_t(); nv.nvrtcGetProgramLogSize(prog, ctypes.byref(n)); log = ctypes.create_string_buffer(n.value); nv.nvrtcGetProgramLog(prog, log)
print('nvrtc:', 'OK' if rc == 0 else f'FAILED ({rc})'); print(log.value.decode()[:3000])
