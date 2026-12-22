// The Spring Boot starter and producer. `producer.loader` is `spring-boot`, target tier 1, with
// the `_` vs `__` divergence documented in java/docs/MODULES.md. Ships the missing layers as
// Spring machinery (an EnvironmentPostProcessor for _FILE indirection) rather than describing a
// dialect nothing implements.
description = "terrace-config-spring: the _FILE indirection layer over Spring's Binder, and " +
    "`SpringContractMain`, the build-time producer of its contract, target tier 1. " +
    "See java/README.md."

plugins {
    id("terrace-config.lombok-conventions")
    id("terrace-config.publish-conventions")
}

// Spring Boot 4.2 removed the `EnvironmentPostProcessor` interface Spring Boot 3 loads, and Spring
// Boot 3 does not have its replacement, so the Spring Boot 3 post-processor compiles against Spring
// Boot 3 in a source set of its own. Its classes join `main`'s output, so the jar serves both.
val boot3: SourceSet by sourceSets.creating {
    compileClasspath += files(sourceSets.main.get().java.classesDirectory)
}
sourceSets.main.get().output.dir(boot3.java.classesDirectory)

val boot3Test: SourceSet by sourceSets.creating {
    compileClasspath += sourceSets.main.get().output
    runtimeClasspath += sourceSets.main.get().output
}

val boot3TestTask = tasks.register<Test>("boot3Test") {
    description = "Runs the Spring Boot 3 registration against Spring Boot 3."
    group = LifecycleBasePlugin.VERIFICATION_GROUP
    testClassesDirs = boot3Test.output.classesDirs
    classpath = boot3Test.runtimeClasspath
    useJUnitPlatform()
}

tasks.test { dependsOn(boot3TestTask) }

tasks.named<Checkstyle>("checkstyleBoot3Test") {
    configFile = rootProject.file("config/checkstyle/checkstyle-test.xml")
}

tasks.matching { it.name == "sourcesJar" }.configureEach { (this as Jar).from(boot3.allJava) }

// Deliberately no Jackson dependency at runtime, declared or transitive-pinned: at runtime this
// module only ever touches JSON through Spring's own `Binder`/`ObjectMapper`, so it automatically
// follows whichever Jackson major version the app's own Spring Boot BOM resolves (2.x under Boot
// 3, 3.x under Boot 4's `tools.jackson` coordinates). `SpringContractMain` runs at build time and
// needs the Jackson 2 codec, so it compiles against it `compileOnly` and finds it on the
// generator's own classpath (see `SpringContractMain`), never on the service's. No
// `-spring-boot4` sibling is needed; java/docs/JACKSON.md has the reasoning.
dependencies {
    implementation(project(":terrace-config-core"))
    implementation(project(":terrace-config-annotations"))
    implementation(libs.spring.boot.starter)
    // jspecify's own guidance, not `compileOnly`; see gradle/libs.versions.toml and
    // terrace-config-annotations/build.gradle.kts for the one deliberate exception to it.
    implementation(libs.jspecify)
    compileOnly(project(":terrace-config-core-jackson2"))
    compileOnly(libs.jackson.databind)
    testImplementation(libs.spring.boot.starter.test)
    testImplementation(project(":terrace-config-core-jackson2"))
    testImplementation(libs.jackson.databind)
    testCompileOnly(project(":terrace-config-processor"))
    testAnnotationProcessor(project(":terrace-config-processor"))
    "boot3CompileOnly"(libs.spring.boot3)
    "boot3TestImplementation"(libs.spring.boot3)
    "boot3TestImplementation"(project(":terrace-config-core"))
    "boot3TestImplementation"(platform(libs.junit.bom))
    "boot3TestImplementation"("org.junit.jupiter:junit-jupiter")
    "boot3TestImplementation"(libs.assertj.core)
    "boot3TestRuntimeOnly"("org.junit.platform:junit-platform-launcher")
}
