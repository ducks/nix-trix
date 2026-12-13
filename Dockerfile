FROM rust:1.94.1-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY static ./static
COPY tests ./tests
COPY trix ./trix
COPY config ./config
RUN cargo build --release --locked && cargo test --locked

FROM debian:bookworm-slim
RUN groupadd --gid 10001 trix && useradd --uid 10001 --gid trix --no-create-home trix \
    && mkdir -p /app/var && chown trix:trix /app/var
WORKDIR /app
COPY --from=builder /build/target/release/nix-trix /usr/local/bin/nix-trix
COPY trix ./trix
COPY config/container.toml ./config/site.toml
USER 10001:10001
EXPOSE 3187
VOLUME ["/app/var"]
ENTRYPOINT ["nix-trix"]
CMD ["serve"]
