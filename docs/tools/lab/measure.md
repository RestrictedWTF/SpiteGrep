# Measurement launcher

[Source](../../../tools/lab/measure.py)

Pin the Python process while starting the lab. The Windows child inherits the selected CPU mask. The child writes CSV directly to a file. Clock reads occur inside the Rust process. The launcher restores its original mask when the run exits.
