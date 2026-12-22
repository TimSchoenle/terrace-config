package de.timscho.config.spring;

import static org.assertj.core.api.Assertions.assertThat;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.springframework.boot.SpringBootVersion;
import org.springframework.boot.builder.SpringApplicationBuilder;
import org.springframework.context.ConfigurableApplicationContext;
import org.springframework.core.env.StandardEnvironment;
import org.springframework.core.env.SystemEnvironmentPropertySource;

/** Boots a real Spring Boot 3 application, so the {@code spring.factories} registration is covered too. */
class Boot3FileIndirectionTest {

    @TempDir
    Path tempDir;

    @Test
    void a_file_suffixed_variable_supplies_the_property_its_target_names() throws IOException {
        assertThat(SpringBootVersion.getVersion()).startsWith("3.");
        Path secret = tempDir.resolve("token");
        Files.writeString(secret, "s3cr3t\n");
        StandardEnvironment environment = new StandardEnvironment();
        environment
                .getPropertySources()
                .replace(
                        StandardEnvironment.SYSTEM_ENVIRONMENT_PROPERTY_SOURCE_NAME,
                        new SystemEnvironmentPropertySource(
                                StandardEnvironment.SYSTEM_ENVIRONMENT_PROPERTY_SOURCE_NAME,
                                Map.of("MYAPP_GITHUB_TOKEN_FILE", secret.toString())));

        try (ConfigurableApplicationContext context = new SpringApplicationBuilder(Boot3FileIndirectionTest.class)
                .environment(environment)
                .run()) {
            assertThat(context.getEnvironment().getProperty("myapp.github.token"))
                    .isEqualTo("s3cr3t");
        }
    }
}
