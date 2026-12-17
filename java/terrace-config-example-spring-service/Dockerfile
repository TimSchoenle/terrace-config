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

FROM eclipse-temurin:25.0.5.1_2-jdk-noble@sha256:0538ad255ad3893e3598b0b46f0314ae258481d483428c28f0ec3743602ac210 AS build
COPY --from=terrace-contract /terrace-contract /usr/local/bin/terrace-contract
ENV TERRACE_CONTRACT_BIN=/usr/local/bin/terrace-contract
# Read by `terraceContract` as app.revision and app.created; unset leaves them out.
ARG TERRACE_CONTRACT_REVISION
ARG TERRACE_CONTRACT_CREATED
WORKDIR /src
COPY . .
RUN ./gradlew --no-daemon --console=plain :terrace-config-example-spring-service:installDist :terrace-config-example-spring-service:terraceContract

FROM eclipse-temurin:25.0.5.1_2-jre-noble@sha256:4d4dcd22a86e89648ddee73ca484ae307df38d26c33a7475fe0b0458d2da2c0e
COPY --from=build /src/terrace-config-example-spring-service/build/install/terrace-config-example-spring-service /app
COPY --from=build /src/terrace-config-example-spring-service/build/terrace/contract.json /config/contract.json
# terrace-config:labels:begin
LABEL dev.terrace.config.contract.version="1" \
      dev.terrace.config.contract.path="/config/contract.json" \
      dev.terrace.config.prefix="ORDERS_"
# terrace-config:labels:end
USER 65532:65532
ENTRYPOINT ["/app/bin/terrace-config-example-spring-service"]
