# Build stage
FROM rust:1.97-slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
# The migrations are embedded into the binary at compile time.
COPY migrations ./migrations
RUN cargo build --release --locked

# Runtime stage
FROM debian:bookworm-slim
RUN useradd --system --no-create-home stockio
COPY --from=builder /app/target/release/stockio-backend /usr/local/bin/stockio-backend
# Uploaded images; mount a volume here to keep them.
RUN mkdir -p /app/uploads && chown stockio /app/uploads
ENV UPLOAD_DIR=/app/uploads
USER stockio
ENV BIND_ADDR=0.0.0.0:3000
EXPOSE 3000
# The server shuts down gracefully on SIGINT.
STOPSIGNAL SIGINT
CMD ["stockio-backend"]
