# Validation

Headless plugin validation of the M0 build on Linux. A real DAW load is not covered here and stays open for the owner to run.

## VST3: Steinberg VST3 SDK validator

Built from the Steinberg VST3 SDK 3.8.1 (commit 3cdf9ca), with the hosting samples trimmed to the `validator` target.

Run against `soundbird.vst3` built by `cargo xtask bundle soundbird` (debug profile, plugin commit cbd04cb).

```
Result: 47 tests passed, 0 tests failed
VST3_VALIDATOR_EXIT=0
```

## CLAP: clap-validator

clap-validator 0.3.2-127-g152b982 (ubuntu-22.04 release archive), run against `soundbird.clap`.

Debug bundle, plugin commit cbd04cb:

```
44 tests run, 32 passed, 2 failed, 0 warnings, 10 skipped
```

Release bundle (`cargo xtask bundle soundbird --release`), same sources:

```
44 tests run, 32 passed, 2 failed, 0 warnings, 10 skipped
CLAP_RELEASE_VALIDATOR_EXIT=1
```

The two failing tests:

- `param-conversions`: CRASHED with `attempt to divide by zero. This is a bug in the validator`. The plugin has no parameters, and the validator divides by the parameter count. This is a validator defect, not a plugin defect.
- `state-invalid-random`: CRASHED with SIGABRT. nih-plug's CLAP wrapper aborts when fed random state bytes: `memory allocation of 1025222176999353387 bytes failed`, plus a debug assertion `Error or end of stream while reading the state length from the stream`. The plugin persists no state yet, but the abort happens inside nih-plug's wrapper at `nih_plug/src/wrapper/clap/wrapper.rs`, pinned at `de421011`. Open: fix upstream or pin a newer nih-plug that handles invalid state.

## Open

- A real DAW load on Windows, Linux and macOS. Owner to run.
- The two CLAP findings above.
