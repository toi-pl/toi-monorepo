import argparse, subprocess, sys, tarfile
from typing import cast
from pathlib import Path

REQUIRED = ["pkg.conf", "docs/stmt.tex", "docs/in.tex", "docs/out.tex"]


def main() -> None:
    parser = argparse.ArgumentParser()
    _ = parser.add_argument("path", type=Path)
    args = parser.parse_args()

    src = cast(Path, args.path).resolve()
    out = f"{src.name}.tar.zst"

    missing = [f for f in REQUIRED if not (src / f).is_file()]
    if missing:
        sys.exit(f"missing: {', '.join(missing)}")

    with subprocess.Popen(["zstd", "-q", "-f", "-19", "-o", out], stdin=subprocess.PIPE) as zstd:
        with tarfile.open(fileobj=zstd.stdin, mode="w|") as tar:
            for f in sorted(src.rglob("*")):
                if f.is_file():
                    tar.add(f, arcname=f.relative_to(src))


if __name__ == "__main__":
    main()
