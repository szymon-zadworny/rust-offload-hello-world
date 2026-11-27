# Rust `std::offload` hello world

This repository contains a vector addition Rust hello world. It can only run on Linux machines
with an Nvidia GPU.

## Hardware requirements
The build script has been configured for Nvidia Hopper GPUs (SM90). If your Nvidia GPU has a
different architecture you need to change the `-Ctarget-cpu` flag inside `build.sh`. You can check
out available architectures with

```
rustc --print target-cpus --target nvptx64-nvidia-cuda
```

If your target-cpu doesn't match your actual hardware the binary will compile but nothing will be
offloaded - the program will halt due to a panic.

## Software dependencies
- CUDA drivers
- nvidia-cuda-toolkit
- A Rust toolchain with `std::offload` support as per the
[installation guide](https://rustc-dev-guide.rust-lang.org/offload/installation.html)

## Build instructions
Run

```bash
./build.sh
```

The resulting binary is placed inside `target/release/offload-hello-world`.

## Debugging
The program respects OpenMP runtime
[environment variables](https://openmp.llvm.org/design/Runtimes.html).

> [!Warning]
> To keep the example simple the code halts on panic. If you see a 100% CPU usage spike you've
> probably ran into a panic.

## Limitations
- The `#![no_std]` device code requirement leaks into host code. 
- You need to separate device and host code with `#[cfg]` attributes so that the compilation doesn't
fail on each target.
- The borrow checker doesn't fully support GPU targets. The program compiles successfully even
though the mutable borrow inside the `vector_add` kernel happens on multiple threads at once.
