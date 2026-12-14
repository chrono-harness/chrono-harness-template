"""Observe the native proof link through the calling interpreter."""
import subprocess
import sys
import tempfile
from pathlib import Path

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        launcher = Path(__file__).with_name("launch.sh")
        subprocess.run(["/bin/sh", launcher, "link_observer.abi3.so", directory], check=True)
        sys.path.insert(0, directory)
        from link_observer import run

    raise SystemExit(run(__file__, sys.argv[1:]))
