# The orders service, configured through Spring Boot, with its contract inside.
#
# Build from java/, which holds the Gradle build this module belongs to:
#
#     docker build -f terrace-config-example-spring-service/Dockerfile \
#         --build-arg TERRACE_CONTRACT_REVISION="$(git rev-parse HEAD)" -t orders-service .
#
# The build stage runs `terraceContract`, which emits the contract from the configuration types,
# stamps it and conforms it, so an image whose contract does not conform is never built.

FROM ghcr.io/timschoenle/terrace-contract:0.12 AS terrace-contract

FROM eclipse-temurin:25.0.5.1_2-jdk-noble@sha256:4b8048a40721206a8880e8cd3a6a699fb3d94be4afb5c8ff587bbd8b303149a1 AS build
COPY --from=terrace-contract /terrace-contract /usr/local/bin/terrace-contract
ENV TERRACE_CONTRACT_BIN=/usr/local/bin/terrace-contract
# Read by `terraceContract` as app.revision and app.created; unset leaves them out.
ARG TERRACE_CONTRACT_REVISION
ARG TERRACE_CONTRACT_CREATED
WORKDIR /src
COPY . .
RUN ./gradlew --no-daemon --console=plain :terrace-config-example-spring-service:installDist :terrace-config-example-spring-service:terraceContract

FROM eclipse-temurin:25.0.5.1_2-jre-noble@sha256:e1f573688f5faf6da5726c0edc3a52bfd8b160f512532ba3aa5a37a79d5c9ffb
COPY --from=build /src/terrace-config-example-spring-service/build/install/terrace-config-example-spring-service /app
COPY --from=build /src/terrace-config-example-spring-service/build/terrace/contract.json /config/contract.json
# terrace-config:labels:begin
LABEL dev.terrace.config.contract.version="1" \
      dev.terrace.config.contract.path="/config/contract.json" \
      dev.terrace.config.prefix="ORDERS_"
# terrace-config:labels:end
USER 65532:65532
ENTRYPOINT ["/app/bin/terrace-config-example-spring-service"]
