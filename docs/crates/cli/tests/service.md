# Independent service clients

[Source](../../../../crates/cli/tests/service.rs)

Launch the server in a temporary tree and wait for readiness. Invoke distinct CLI processes to confirm stale reads only on explicit snapshot reuse, forced refresh of a same-size edit, automatic membership changes, cache eviction, status codes and handling of invalid requests. Check a large binary payload across frames and six simultaneous clients. Verify a second listener cannot take the name. Stop the service, wait for exit and require subsequent clients to fail. Reject incompatible flag combinations.
