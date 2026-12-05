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

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime

WORKDIR /app
COPY --from=release-build /app/target/release/wordspies /usr/local/bin/wordspies
COPY --from=release-build /app/wordlist ./wordlist

ENV RUST_LOG=info
EXPOSE 8080
USER nonroot
ENTRYPOINT ["wordspies"]
