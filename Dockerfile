FROM rust:1-alpine AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM scratch
COPY --from=build /app/target/release/sap-btp-cf-helloworld-rust /app
ENV PORT=8080
EXPOSE 8080
ENTRYPOINT ["/app"]
