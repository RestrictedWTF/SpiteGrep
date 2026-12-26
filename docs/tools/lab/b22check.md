# Independent process and CLI controls

[Source](../../../tools/lab/b22check.py)

Gate a new PowerShell process on stdin, place it in a private Windows job and inspect the lifetime process count after the smoke tests exit. No process limit is imposed. The paired control swaps two identical filenames between two temporary directories. It checks stdout against the B12 and B22 oracles on every launch. Warmups are excluded.

## B31

The optional module directory is resolved before launching the test. Pass it through the child environment so a host comparison can target the packaged module. With no argument use the ordinary embed build.
