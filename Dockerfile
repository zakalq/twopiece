FROM rust:1-bookworm AS build
RUN rustup target add wasm32-unknown-unknown && cargo install wasm-pack --locked
WORKDIR /app
COPY . .
RUN wasm-pack build client --target web --out-dir web/pkg --no-opt \
 && cargo build --release --locked -p server

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /app/target/release/server ./server
COPY --from=build /app/client/web ./client/web
COPY --from=build /app/assets ./assets
ENV ADDR=0.0.0.0:8080
EXPOSE 8080
USER nobody
CMD ["./server"]
