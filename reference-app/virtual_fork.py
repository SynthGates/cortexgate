"""Open a review only in a configured, dedicated demo upstream."""
import argparse
from pathlib import Path
import re
import subprocess as sp

parser = argparse.ArgumentParser()
parser.add_argument('repo')
parser.add_argument('issue')
parser.add_argument('--submit', action='store_true')
args = parser.parse_args()
if not re.fullmatch(r'[A-Za-z0-9_-]+/invoice-demo', args.repo) or not re.fullmatch(r'DEMO-[0-9]+', args.issue):
    parser.error('use org/invoice-demo and a DEMO issue')
seed = Path(__file__).resolve().parent / 'invoice'
for name in ('invoice.py', 'check.py', 'cortex-secret.toml'):
    if Path(name).read_bytes() != (seed / name).read_bytes():
        raise SystemExit('expected a clean copy of the invoice demo')
verify = 'python3 -B check.py'
for op in [
    ['vc', 'fork', args.repo],
    ['vc', 'sync'],
    ['batch', '--verify-cmd', verify, 'SUB', 'invoice.py', 'return cents', 'return cents + cents * rate // 100'],
    ['vc', 'ship', '--issue', args.issue, '-m', 'Apply invoice tax', '--verify-cmd', verify],
    ['vc', 'pr', 'open', '--to', args.repo, '--issue', args.issue, '--verify-cmd', verify],
]:
    if args.submit:
        sp.run(['csx', *op], check=True)
    else:
        print(['csx', *op])
