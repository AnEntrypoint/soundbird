# Validation

Headless plugin validation of the M0 build on Linux. A real DAW load is not covered here and stays open for the owner to run.

## VST3: Steinberg VST3 SDK validator

Built from the Steinberg VST3 SDK 3.8.1 (commit 3cdf9ca), with the hosting samples trimmed to the `validator` target.

Run against the release bundle built from the current crate code (commit 2490b63):

```
Result: 47 tests passed, 0 tests failed
VST3_VALIDATOR_EXIT=0
```

## CLAP: clap-validator

clap-validator 0.3.2-127-g152b982 (ubuntu-22.04 release archive).

Before the fix (commit cbd04cb, no parameters, unpatched nih-plug):

```
44 tests run, 32 passed, 2 failed, 0 warnings, 10 skipped
```

The two failures were:

- `param-conversions`: CRASHED with `attempt to divide by zero. This is a bug in the validator`. The plugin had no parameters.
- `state-invalid-random`: CRASHED with SIGABRT. nih-plug's CLAP state loader called `Vec::with_capacity` on a length read from the stream, so random bytes asked for up to 2^64 bytes.

### Fix

- nih-plug is vendored at `vendor/nih-plug` (commit 473669f, with the workspace member list stripped and the outer workspace excluding it). `ext_state_load` now rejects a state length above 256 MiB before allocating, and keeps the upstream read path.
- The plugin declares one parameter, `Gain` (commit 2490b63), so the validator has a parameter to test.

Witness that the two formerly crashing tests now pass, run alone on the release bundle:

```
2 tests run, 2 passed, 0 failed, 0 warnings, 0 skipped
RC=0
```

### Open: state reproducibility

Adding the `Gain` parameter exposed three failures on the release bundle:

```
44 tests run, 33 passed, 3 failed, 0 warnings, 8 skipped
state-reproducibility-basic FAILED, state-reproducibility-buffered FAILED, state-reproducibility-binary FAILED
After reloading the state, these parameter values changed
  - Gain (3165055) - 0.5 (0.5000) vs 0.055577405 (0.0556)
```

Experiments that did not change the failure:

- Advancing the smoother with `smoothed.next()` in `process`.
- Removing the logarithmic smoother.
- A linear 0..1 range instead of the skewed dB range.
- Restoring the upstream read path in `ext_state_load` and keeping only the length bound.

Root cause not found. Next step: trace the validator's parameter events and the state bytes at the nih-plug wrapper.

## LibJS C++ build on Windows

Workflow: `.github/workflows/libjs-windows.yml`. It checks out Ladybird at `480fdb1`, installs LLVM 22.1.8, Ninja and pkg-config, selects Rust 1.98.0 (the toolchain Ladybird pins), configures `js` with the vcpkg manifest in `vcpkg/` and the overlay triplet in `vcpkg/triplets/`, then builds the `js` target. The manifest is derived from Ladybird's pinned `vcpkg.json` (baseline and overrides), restricted to the Windows dependencies that `check_for_dependencies.cmake` and the libraries require. No binary cache is used.

CI witness, run 47794613567 for commit 2f51289:

```
Install LLVM, Ninja and pkg-config: success
Select the Rust toolchain pinned by Ladybird: success
Configure LibJS with the vcpkg manifest: success
Build the js target: success
```

## Open

- A real DAW load on Windows, Linux and macOS. Owner to run.
- The `state-reproducibility-*` failures above.
