# MIPS32

## Installation Steps

### Prerequis

```text
rustup toolchain install nightly --component rust-src
```

### Compilation

```text
cargo +nightly build --target mipsel-unknown-none -Z build-std=core,compiler_builtins
```
