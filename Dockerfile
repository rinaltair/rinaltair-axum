FROM rust:1.86-bookworm AS builder
WORKDIR /app
COPY Cargo.toml .
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/axum-payment-gateway /usr/local/bin/axum-payment-gateway
COPY migrations ./migrations
EXPOSE 8080
CMD ["axum-payment-gateway"]
