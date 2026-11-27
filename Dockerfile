FROM rust:1.88-bookworm AS source

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
COPY wordlist ./wordlist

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
