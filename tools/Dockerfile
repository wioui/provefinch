FROM rust:1.101.0-bookworm@sha256:2c873f08f668851095c2df73442a1a3097ba696d5a3ad46b05b52b69cf6b2e19

RUN apt-get update \
    && apt-get install -y --no-install-recommends musl-tools cmake git \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add aarch64-unknown-linux-musl x86_64-unknown-linux-musl

# The C code (aws-lc-sys) uses musl-gcc. Rust keeps its own static-pie linking
# flags for the musl targets; do not point CARGO_TARGET_*_LINKER at musl-gcc,
# which links a dynamic binary that needs /lib/ld-musl and fails on Rosetta.
ENV CC_aarch64_unknown_linux_musl=musl-gcc \
    CC_x86_64_unknown_linux_musl=musl-gcc
