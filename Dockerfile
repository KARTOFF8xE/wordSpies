FROM rust:1.88-bookworm AS source

WORKDIR /app
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/tests ./tests
COPY backend/wordlist ./wordlist

FROM source AS test
RUN cargo test --all-targets --locked

FROM source AS release-build
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

WORKDIR /app
COPY --from=release-build /app/target/release/codenames /usr/local/bin/codenames
COPY --from=release-build /app/wordlist ./wordlist

ENV RUST_LOG=info
EXPOSE 8080
ENTRYPOINT ["codenames"]
