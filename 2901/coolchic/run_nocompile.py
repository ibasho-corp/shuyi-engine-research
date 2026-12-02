"""Run a Cool-chic script with torch.compile replaced by the identity.

The Windows CUDA torch wheel has no Triton, so Inductor cannot compile, and
TORCH_COMPILE_DISABLE=1 makes Cool-chic's `fullgraph=True` call raise
"found no compiled frames". Replacing torch.compile keeps the model eager
without touching Cool-chic's files.

Usage: python run_nocompile.py <cool-chic script.py> [args...]
"""
import os
import runpy
import sys

import torch


def _identity_compile(model=None, **_kwargs):
    if model is None:
        return lambda fn: fn
    return model


torch.compile = _identity_compile

script = os.path.abspath(sys.argv[1])
sys.path.insert(0, os.path.dirname(script))
sys.argv = sys.argv[1:]
runpy.run_path(script, run_name="__main__")
