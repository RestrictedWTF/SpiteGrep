# Windows affinity

[Source](../../../tools/lab/host.py)

Read group-zero CPU sets from Windows. Select an allowed logical processor in the highest efficiency class that has a second thread on its physical core. This identifies performance cores on the tested hybrid CPU. Override the selection with `SPITE_CPU`.

Save the current process mask, constrain the process during child creation and restore it on exit. This does not reserve a core or keep its sibling idle. The selection rule is specific to this experiment. It does not support arbitrary CPU groups or non-SMT performance cores.

B3 also accepts additional processor indices in the same group. Build a union mask during launch and restore the parent's original mask immediately afterward. Check the child mask separately.
