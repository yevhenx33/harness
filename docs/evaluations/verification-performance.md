# Disposable verification builds

## Frozen comparison

Base `ac2cafdeb6fe7f794af3b72fbdc7301531ccb8e0`. One Linux host, Python 3.11.15,
Rust/Cargo 1.75.0, local dependency registry, two Cargo jobs and no concurrent
arms. The earlier 60.18 s canonical run spent 18.18 s and 32.85 s in the two
Cargo build phases. This observation motivated the change and is excluded
from the paired sample.

Run four sequential pairs in order AB, BA, AB, BA. A uses the original Cargo
test defaults (full debug information and incremental workspace compilation).
B disables both for the two disposable Cargo test builds. Both run the same
candidate suite including the new verifier regression, unchanged package
features, separate locked commands, debug assertions and overflow checks.
Keep the same release base, tools, sources and checks throughout.

Each arm starts with a fresh external target. Run the entire verifier twice
using that directory, then discard it. Time the fresh run and unchanged warm
rerun separately. The only harness adjustment is to supply the directory
across the two invocations. Directory setup and removal are outside those
measurements. The warm scenario is diagnostic. Normal verification retains
nothing between runs. Leave filesystem and registry caches alone.

Primary evidence is the paired fresh wall time and CPU. Require consistent
direction across both orders and lower build work for a local improvement.
Report mixed results separately, retain failures, compare test identities
and record host load, filesystem outputs and allocated target size. Do not
retry unfavorable observations. Stop within 12 minutes and 2 GiB peak.

## Local result

On 16 December 2026 from 13:32:45 to 13:42:07 in Kraków, all 16 invocations
passed 11 gates and the same 84 named tests. Each fresh candidate saved
7.33–10.08 seconds. Mean fresh wall time fell from 63.25 to 54.77 seconds
(13.4%) and mean process CPU from 112.96 to 97.54 seconds (13.7%). The
unchanged warm runs split two wins and two losses. There is no consistent
warm improvement. The comparison covers one local machine and one source
revision. Hosted CI performance and edited incremental rebuilds remain untested.

| Pair and order | Fresh A (s) | Fresh B (s) | Fresh CPU A (s) | Fresh CPU B (s) | Warm A (s) | Warm B (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 AB | 64.84 | 56.78 | 115.61 | 100.67 | 10.50 | 9.64 |
| 2 BA | 64.57 | 54.49 | 113.46 | 96.81 | 9.48 | 9.82 |
| 3 AB | 62.19 | 53.75 | 112.21 | 95.05 | 9.37 | 9.34 |
| 4 BA | 61.38 | 54.05 | 110.57 | 97.63 | 9.38 | 9.62 |

Cargo's two sequential fresh build phases together took 52.15–55.36 seconds
in A and 44.49–46.71 in B. Mean allocated build space after a fresh run
fell from 527.1 to 383.0 MiB. GNU time filesystem output counts fell from
1,369,112 to 1,023,576 in every fresh pair and were 184,696 throughout
the warm runs. These are output counters, not physical disk traffic.
The largest observed build directory was 527.2 MiB. Allocation was sampled
after each run, so short-lived peaks are unknown. One-minute host load
averages at run boundaries ranged from 1.98 to 7.22 on 16 available CPUs.
The host was shared and the sample is too small to estimate tail latency.

In pair 4B the monitor journal interrupted the Rust result line for
`ambiguous_status_write_reconciles_before_replaying`. The external name
comparison stopped after the fresh run. The raw line still contained the
test name and success marker. The Rust suite reported 27 passes and zero
failures. Removing the interleaved journal prefix for comparison restored
the exact same 84 names. The warm run used the same target after a 10-second
gap. No trial was discarded or repeated.

## Reproduction and debugging

The benchmark used 84 tests, including 30 Python tests. The combined release
adds other tests. To reconstruct the benchmark, start in a clean, disposable
checkout of `ac2cafdeb6fe7f794af3b72fbdc7301531ccb8e0` with full Git history.
Set `release` to the release commit containing this report. Overlay only the
two Python files below and the frozen prefix of this document. The policy
check reads Markdown, so the exact input includes that prefix through the
last line of the frozen comparison, including its newline.

```sh
set -eo pipefail
export HARNESS_RELEASE_BASE=ac2cafdeb6fe7f794af3b72fbdc7301531ccb8e0
export PYTHONDONTWRITEBYTECODE=1
test "$(git rev-parse HEAD)" = "$HARNESS_RELEASE_BASE"
test -z "$(git status --porcelain)"
for path in scripts/verify_harness.py tests/test_verify_harness.py; do
  git show "${release:?set release to the reporting commit}:$path" > "$path"
done
report=docs/evaluations/verification-performance.md
git show "$release:$report" | sed '/^## Local result/,$d' | head -n -1 > "$report"
sha256sum --check <<'FROZEN'
b75439f866c021f4bb3137127bbb202bda16cbda686740c04c3c8fb660e999fd  scripts/verify_harness.py
740ac1e4143935dbf47b45c15001516e7f312a04934e3d03392c2a9e6791aaf8  tests/test_verify_harness.py
9a6ed238c609cb6b1cc10d44efda3ada85a91377e191e367bc06fe959c8f48d7  docs/evaluations/verification-performance.md
FROZEN
```

Save A outside the checkout using `git show "$HARNESS_RELEASE_BASE:scripts/verify_harness.py"`.
Use the overlaid verifier for B. Leave Cargo profile overrides unset.
For each arm, pass that arm's verifier
source and the same fresh external directory to the following command twice.
Only use trusted verifier source. Both arms use the candidate checkout for
the tests themselves. The filename supplied to the loader keeps release and
package checks rooted at the same checkout.

```sh
/usr/bin/time -f '%e %U %S %O %M %x' python3.11 -B -c '
import contextlib, sys
from pathlib import Path
__file__ = str(Path("scripts/verify_harness.py").resolve())
__name__ = "paired"
exec(compile(Path(sys.argv[1]).read_bytes(), __file__, "exec"))
TemporaryDirectory = lambda **kwargs: contextlib.nullcontext(sys.argv[2])
sys.exit(main())
' "$verifier" "$build"
```

Record elapsed, user and system seconds, output count, maximum RSS in KiB
and exit code. Record `du -sk "$build"` and sample `/proc/loadavg` around
each run. Compare named results and suite totals. Retire only that disposable
target after the warm run. Normal verification still owns its temporary
directory and needs no benchmark wrapper or persistent cache.

The verifier omits Cargo test debug information and incremental state by
default. For source locations in backtraces and the original build settings,
use the following command. It affects this invocation only.

```sh
CARGO_PROFILE_TEST_DEBUG=2 CARGO_PROFILE_TEST_INCREMENTAL=true \
  RUST_BACKTRACE=1 python3.11 -B scripts/verify_harness.py
```
