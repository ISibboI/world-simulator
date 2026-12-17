"""#268: largest |carbon closure residual| per seed and snapshots with a crust-ledger residual.
Usage: python3 closure.py RUN..."""
import sys, statistics as st
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / 'issue-267' / 'tools'))
from analyse import parse_log
for run in sys.argv[1:]:
    cl, res, sec = [], 0, []
    for seed in sorted(Path(run).glob('seed-*')):
        snaps, _ = parse_log(seed / 'log.txt')
        v = [abs(s['carbon closure mol']) for s in snaps if 'carbon closure mol' in s]
        cl.append(max(v) if v else float('nan'))
        res += sum(1 for s in snaps if 'residual line' in s)
    print(run, 'max |carbon closure| mol per seed, mean', f'{st.mean(cl):.2g}', 'max', f'{max(cl):.2g}', '| snapshots with ledger residual', res)
