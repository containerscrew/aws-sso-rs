# Floci integration tests

This directory contains local infrastructure for tests that exercise the AWS SDK adapters against
[Floci](https://floci.io/floci/). It does not contain real AWS credentials and must never use a real
AWS endpoint.

The first contract test covers public OIDC client registration and the start of device
authorization. It deliberately stops before browser approval, so it needs no seeded Identity Store
user and cannot write `~/.aws/credentials`.

Run it with:

```shell
make test-integration
```

The Make target starts Floci, waits up to 30 seconds for its health endpoint, runs only the ignored
Floci test with visible output, and stops the container even when the test fails. Run `make test`
separately for unit tests; it does not start or execute integration tests. The target prefers
`docker compose` when available and otherwise uses `podman-compose`. You can force either backend,
for example with `make test-integration COMPOSE=podman-compose`.

Set `FLOCI_ENDPOINT` if the emulator is exposed somewhere other than
`http://localhost:4566`.

The `--nocapture` argument displays response metadata from the test. Secrets, device codes, user
codes, and the complete verification URL are deliberately redacted. The Compose port is bound to
host loopback, so use `localhost:4566`; `0.0.0.0` is a listening address, not a browser destination.

Floci also documents a web console at `http://localhost:4566/_floci/ui`. Starting that sidecar
requires access to the host container runtime, so this minimal test setup does not mount the Docker
socket. The OIDC API has no list-clients operation; use the contract-test output to inspect this
particular exchange.

## Extending the fixture

A full access-portal test will need deterministic setup for:

1. an Organization and one or more accounts;
2. an IAM Identity Center instance and Identity Store user;
3. a permission set and account assignment for that user;
4. `FLOCI_SERVICES_SSOOIDC_LOCAL_PRINCIPAL_ID` set to the seeded user ID;
5. local approval of the device URL before polling `CreateToken`;
6. assertions for `ListAccounts`, `ListAccountRoles`, and `GetRoleCredentials`.

Keep that setup in this directory when it is added. Keep the Rust tests in `tests/`, mark them
ignored unless CI starts Floci explicitly, and call library functions rather than the binary so a
test can never open the real browser or overwrite the user's credentials file.
