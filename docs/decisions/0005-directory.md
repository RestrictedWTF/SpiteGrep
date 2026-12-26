# 0005 · Overlap directory traversal with search

Accepted for B5.

With N workers, start N minus one consumers and use the caller to enumerate files. Send discovered paths to a shared channel as soon as they are available. After enumeration the caller closes the channel and joins the consumers as the final search worker. Each thread reuses a scratch vector. Hold the receiver lock only while acquiring a file. Faster workers can take additional files.

Store positive results by file and sort them by path before output. Count mode formats only the paths it prints. This preserves serial ordering without waiting for the complete sorted path list before searching. The unbounded path queue and buffered output can use substantial memory. Keep the existing static scheduler for comparisons. Serial input and parallel single-file search keep the B4 behavior.

Measure Windows attribution and throughput in separate runs. Match the B4 entry executable and exclude tracing from competitive comparisons. Use both pipes and redirected files to check sensitivity to the parent harness.
