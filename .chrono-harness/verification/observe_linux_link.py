"""Run the native link observer with the identity of the calling interpreter."""
import os
from pathlib import Path
import platform
import sys

if __name__ == "__main__":
    executable = Path(__file__).with_name("link-observer") / "bin" / sys.platform / "observe-linux-link"
    os.execv(executable, [executable, "--python-command", platform.python_version(), sys.executable, *sys.argv[1:]])
