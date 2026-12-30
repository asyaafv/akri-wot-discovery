# One image, two programs: the handler (default) and the simulated device.
FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bins && \
    cp target/release/akri-wot-discovery target/release/sim-thing /usr/local/bin/

FROM debian:bookworm-slim
COPY --from=build /usr/local/bin/akri-wot-discovery /usr/local/bin/sim-thing /usr/local/bin/
# Runs as root because the Agent's socket folder on the node belongs to root.
ENTRYPOINT ["akri-wot-discovery"]
