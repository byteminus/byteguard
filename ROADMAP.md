# Project roadmap

## Phase 0 — validate the need

- Compare existing framework-specific authorization regression and architectural testing crates.
- Interview developers and test against real Byteminus applications; collect false positives and maintenance costs.
- Confirm package and repository name availability and framework licensing before a release.

## Phase 1 — declaration-level prototype (initial commit)

- [x] Dependency-free inventory parser, reviewed-baseline comparison and CLI.
- [x] Example inputs, documented exit codes, 12 test cases and CI configuration.
- [ ] Execute the test suite on stable and MSRV Rust, fix any failures, run rustfmt and clippy.
- [ ] Add property tests for malformed input and large-inventory performance tests.

## Phase 2 — verified Laravel Rust adapter

- [ ] Confirm framework availability, version, license and real route-registration API against official source.
- [ ] Extract route metadata from a running example without guessing middleware semantics.
- [ ] Verify method expansion, route groups, fallback routes and policy labels.
- [ ] Test an intentionally vulnerable example and document the adapter's coverage gaps.
- [ ] Keep core independent; version adapter separately when appropriate.

## Phase 3 — runtime evidence

- [ ] Design a role/tenant request-test matrix and verify the expected HTTP outcomes against a real application.
- [ ] Emit stable machine-readable reports and CI annotations, without leaking secrets.
- [ ] Benchmark and validate examples with BytePOS/WoodLedger/GlassStock where available.

Release gate: CI green, reviewable documentation, demonstrated real use, verified package naming, explicit threat model, and independent security review appropriate to the features. No claims of complete authorization or tenant isolation.
