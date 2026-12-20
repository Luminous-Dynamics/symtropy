#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"
PYTHONWARNINGS=error::ResourceWarning python3 -m unittest discover -s . -p 'test_*.py' -v
