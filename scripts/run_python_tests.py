"""Run unittest discovery from the repository root in two isolated Linux workers."""

import multiprocessing
from multiprocessing.connection import wait
import os
import shutil
import sys
import tempfile
import time
import unittest


def run_suite(suite, log, count):
    # Keep tracebacks and verbose case lines together, even across subprocesses.
    os.dup2(log.fileno(), 1)
    os.dup2(log.fileno(), 2)
    result = unittest.TextTestResult(unittest.TextTestRunner().stream, True, 2)
    result.startTestRun()
    try:
        suite.run(result)
    finally:
        result.stopTestRun()
    result.printErrors()
    count.value = result.testsRun
    if not result.wasSuccessful() or result.skipped:
        for case, reason in result.skipped:
            print(f"Blocked: {case}: {reason}", file=sys.stderr)
        raise SystemExit(1)


def cases(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from cases(item)
        else:
            yield item


def main():
    start = time.monotonic()
    # Replace the script directory just as python -m unittest uses the cwd.
    if not sys.flags.safe_path:
        sys.path[0] = os.getcwd()
    # Discover once before forking. Keep load_tests, class and module fixtures
    # intact. Start the two modules that compile standalone helpers first.
    pending = []
    for suite in unittest.TestLoader().discover("tests"):
        names = [case.id() for case in cases(suite)]
        if names:
            pending.append((names[0].split(".")[0], suite, len(names)))
    pending.sort(key=lambda job: job[0] not in ("test_sync_assessment", "test_skill_catalog"))
    if not pending:
        print("No Python tests discovered", file=sys.stderr)
        return 1

    context = multiprocessing.get_context("fork")
    running = {}
    total = 0
    failed = False
    while pending or running:
        while pending and len(running) < 2:
            name, suite, expected = pending.pop(0)
            log = tempfile.TemporaryFile()
            count = context.RawValue("i", -1)
            worker = context.Process(target=run_suite, args=(suite, log, count))
            worker.start()
            running[worker.sentinel] = worker, log, count, name, expected
        for ready in wait(running):
            worker, log, count, name, expected = running.pop(ready)
            worker.join()
            with log:
                log.seek(0)
                shutil.copyfileobj(log, sys.stderr.buffer)
            if worker.exitcode != 0 or count.value != expected:
                print(f"{name}: exit {worker.exitcode}, completed {count.value} of {expected}",
                      file=sys.stderr)
                failed = True
            total += max(0, count.value)
            worker.close()
    print(f"Ran {total} tests in {time.monotonic() - start:.3f}s", file=sys.stderr)
    print("FAILED" if failed else "OK", file=sys.stderr)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
