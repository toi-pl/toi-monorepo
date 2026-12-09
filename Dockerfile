FROM rust:1 AS build
WORKDIR /toi
COPY . .
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /toi
COPY --from=build /toi/target/release/toi /usr/local/bin/toi
COPY static static
EXPOSE 8080
CMD ["toi"]
