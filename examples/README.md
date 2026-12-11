# Izel Language Examples

This directory contains runnable programs, compiler-pipeline fixtures, and intentional negative diagnostic examples for the Izel toolchain (`izelc`).

## Quick Run

```bash
# Run an example via LLVM MCJIT
izelc examples/showcase_pipeline.iz --run

# Inspect MIR or LLVM IR
izelc examples/hello.iz --emit mir
izelc examples/hello.iz --emit llvm-ir
```

## Categories

### 1. Runnable End-to-End Examples (`izelc <file> --run`)

| File | Demonstrates |
| :--- | :--- |
| `hello.iz` | Basic `std::io::println`, variables, and `forge main()` |
| `getting_started.iz` | Minimal `forge` function and arithmetic |
| `showcase_pipeline.iz` | `@requires`/`@ensures` contracts, `pure forge`, `while` loops, `zone`, and `std::io` |
| `cascade_errors.iz` | Error propagation (`!`) and contextual fallback (`or "..."`) |
| `contracts_valid.iz` | Valid `@requires` and `@ensures` contract annotations |
| `effects_valid.iz` | Effect-annotated `pure` and `with [IO]` functions |
| `witness_valid.iz` | Valid `Witness<T>` refinement type usage |
| `zones_valid.iz` | Scoped `zone` blocks and `zone::allocator()` |
| `test_lex.iz` | Lexer token coverage (strings, numbers, operators) |

### 2. Front-End, Type-Check & MIR Pipeline Examples (`izelc <file> --emit mir`)

These examples exercise syntax, type checking, HIR/MIR lowering, and static analysis for features whose full runtime/heap layouts are still being expanded:

| File | Demonstrates |
| :--- | :--- |
| `collections_test.iz` | `Vec`, `HashMap`, and `BTreeMap` standard collection APIs |
| `duality_types.iz` | `dual shape` symmetric codec/roundtrip elaboration |
| `iter_test.iz` | Pipeline operator (`|>`) and `std::iter` combinators |
| `memory_zones.iz` | Linked node allocation inside a `zone` arena |
| `shape.iz` | `shape` structs and `scroll` enums |
| `temporal_constraints.iz` | Temporal & resource state constraints |
| `test_syntax.iz` | `ward` modules, `weave` traits, `branch` matching, string interpolation |
| `witness_builtins.iz` | Built-in `NonZero<T>`, `InBounds`, and `Sorted` witnesses |

### 3. Intentional Diagnostic & Negative Examples

These files intentionally trigger compiler diagnostics (borrow checker, effect system, witness gating, async rules, or trait coherence) to demonstrate static safety checks:

| File | Expected Diagnostic |
| :--- | :--- |
| `async_test.iz` | `tide` operator rejected outside `flow forge` (`bad_tide`) |
| `borrow_error.iz` | Borrow checker conflict diagnostic |
| `coherence_test.iz` | Overlapping/orphan `weave` implementation check |
| `effect_test.iz` | Unhandled `[IO]` effect in pure context |
| `effects.iz` | Effect row mismatch diagnostic |
| `move_error.iz` | Use-after-move borrow checker diagnostic |
| `test_effects.iz` | Undeclared effect propagation error |
| `traits_test.iz` | Trait/associated type resolution check |
| `witness_test.iz` | `Witness<T>` construction outside `raw`/proof scope |
