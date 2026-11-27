#!/bin/bash

set -e

MANIFEST=$PWD/offload.manifest
CRATE_NAME=offload-hello-world
TOOLCHAIN=offload
# TOOLCHAIN=nightly

# Generate manifest
# Passing the flags that way ensures that they apply only to the current crate and not any
# dependencies
cargo +$TOOLCHAIN rustc --release -- -Zoffload=HostMetadata=$MANIFEST -Zunstable-options

# Generate device code
RUSTFLAGS="-Ctarget-cpu=sm_90 -Zoffload=Device=$MANIFEST -Zunstable-options" cargo +$TOOLCHAIN build --release -Zunstable-options -v --target nvptx64-nvidia-cuda -Zbuild-std=core

# Generate host code
RUSTFLAGS="-C lto=fat -C embed-bitcode=yes -Zoffload=Host=$PWD/target/nvptx64-nvidia-cuda/release/$CRATE_NAME.ptx -Zunstable-options" cargo +$TOOLCHAIN build --release -Zbuild-std=core
