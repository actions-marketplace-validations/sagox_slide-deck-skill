FROM rust:1-slim AS builder
WORKDIR /src
COPY Cargo.toml ./
COPY crates ./crates
RUN cargo build --release --bin slide-deck-skill

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/slide-deck-skill /usr/local/bin/slide-deck-skill
USER nobody
ENTRYPOINT ["slide-deck-skill", "mcp"]
