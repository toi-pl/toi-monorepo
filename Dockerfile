FROM rust:1 AS build
WORKDIR /toi
COPY . .
RUN cargo build --release --locked

FROM debian:bookworm-slim
COPY --from=build /toi/target/release/toi /usr/local/bin/toi
EXPOSE 8080
CMD ["toi"]
