# OxideBench grading image: pinned toolchains, vendored crates, the grader.
# Build from the repository root:
#   docker build -f image/Dockerfile -t oxidebench/grader:dev .
# Changing any pinned version below changes the benchmark version.

ARG RUST_VERSION=1.100.1
FROM rust:${RUST_VERSION}-slim AS base
ARG NIGHTLY=nightly-2026-12-01
ARG NEXTEST_VERSION=0.9.154
RUN apt-get update \
 && apt-get install -y --no-install-recommends curl ca-certificates \
 && rm -rf /var/lib/apt/lists/*
RUN rustup component add clippy rustfmt \
 && rustup toolchain install ${NIGHTLY} --profile minimal --component miri,rust-src \
 && curl -LsSf https://get.nexte.st/${NEXTEST_VERSION}/linux | tar zxf - -C /usr/local/cargo/bin

# Builds the grader itself.
FROM base AS grader
COPY grader /src/grader
RUN cargo build --release --locked --manifest-path /src/grader/Cargo.toml

# Vendors every crate the tasks are allowed to use.
FROM base AS vendor
COPY tasks /bench/tasks
COPY image/vendor-tasks.sh /usr/local/bin/vendor-tasks.sh
RUN sh /usr/local/bin/vendor-tasks.sh

FROM base
ARG NIGHTLY=nightly-2026-12-01
ENV MIRI_SYSROOT=/opt/miri-sysroot
RUN cargo +${NIGHTLY} miri setup && chmod -R a+rX /opt/miri-sysroot
COPY --from=vendor /opt/vendor /opt/vendor
COPY --from=grader /src/grader/target/release/oxb-grade /usr/local/bin/oxb-grade
RUN useradd --uid 10001 --create-home oxb
ENV CARGO_HOME=/tmp/cargo-home \
    OXB_VENDOR_DIR=/opt/vendor \
    OXB_MIRI_TOOLCHAIN=${NIGHTLY} \
    CARGO_TERM_COLOR=never \
    CARGO_INCREMENTAL=0
USER 10001:10001
WORKDIR /work
