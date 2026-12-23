# Hello World HTTP Server

A minimal Rust HTTP server that responds with a crab-decorated `Hello, world!`. It listens on
`0.0.0.0` and uses the `PORT` environment variable, defaulting to port `8080`.

Run it with:

```sh
cargo run
```

Then make a request with:

```sh
curl http://localhost:8080
```

## Deploy to Cloud Foundry

This CF landscape has the `diego_cnb` feature disabled, so the app is pushed as a
prebuilt static Linux binary with the `binary_buildpack`. Build it first:

```sh
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
mkdir -p dist && cp target/x86_64-unknown-linux-musl/release/sap-btp-cf-helloworld-rust dist/
```

Then log in, target your org and space, and push:

```sh
cf login -a <api-endpoint>
cf target -o <org> -s <space>
cf push
```

The manifest assigns a random route. After the push, find the app URL with
`cf apps` and request it with `curl`.

## Deploy to Cloud Foundry as a container image

Requires the `diego_docker` feature flag (`cf feature-flags`) and a registry reachable
from Cloud Foundry.

Build the image for `linux/amd64` (CF cells are amd64, so this matters on Apple Silicon):

```sh
docker build --platform linux/amd64 -t sap-btp-cf-helloworld-rust .
```

Test it locally:

```sh
docker run --rm --platform linux/amd64 -p 8080:8080 sap-btp-cf-helloworld-rust
curl http://localhost:8080
```

Tag and push it to a registry (Docker Hub shown):

```sh
docker login
docker tag sap-btp-cf-helloworld-rust docker.io/<user>/sap-btp-cf-helloworld-rust:latest
docker push docker.io/<user>/sap-btp-cf-helloworld-rust:latest
```

Push the image to CF. An existing buildpack app can't be switched to Docker in place, so
delete it first or use a different app name:

```sh
cf delete sap-btp-cf-helloworld-rust
cf push sap-btp-cf-helloworld-rust \
  --docker-image docker.io/<user>/sap-btp-cf-helloworld-rust:latest \
  --random-route -m 64M
```

For a private registry, add `--docker-username <user>` and export the access token as
`CF_DOCKER_PASSWORD`.
