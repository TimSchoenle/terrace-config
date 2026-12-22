package de.timscho.config.spring;

import org.springframework.boot.EnvironmentPostProcessor;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.context.config.ConfigDataEnvironmentPostProcessor;
import org.springframework.core.Ordered;
import org.springframework.core.env.ConfigurableEnvironment;
import org.springframework.core.env.MapPropertySource;
import org.springframework.core.env.StandardEnvironment;

/**
 * The one layer Spring's own binder does not already give it: {@code <NAME>_FILE=/path} naming a
 * file whose contents supply the key {@code <NAME>} would otherwise have named directly: exactly
 * the convention a mounted Kubernetes {@code Secret} or a Docker Swarm secret is addressed by, and
 * exactly what {@code terrace-config-loader}'s own {@code FileSuffixEnv} layer does for the vanilla
 * loader.
 *
 * <p>Runs once, early ({@link EnvironmentPostProcessor}s run before any bean, including the
 * application's own, is created), over whatever the system environment's own property source
 * ({@link StandardEnvironment#SYSTEM_ENVIRONMENT_PROPERTY_SOURCE_NAME}) enumerates. Every {@code
 * _FILE} variable found becomes one entry in a new {@link MapPropertySource}, keyed by {@link
 * SpringDialect#propertyName(String)} and added at the front of the environment's property sources.
 * This is the same "file layers win" precedence {@code terrace-config-loader}'s own {@code
 * FileLayers} documents, since a mounted secret is assumed more specific than whatever a plain
 * environment variable or configuration file already said.
 *
 * <p>Registered through {@code META-INF/spring.factories}, because it has to run before the {@code
 * AutoConfiguration.imports} mechanism a starter's own auto-configuration would use even exists.
 * Spring Boot 3 does not have the interface implemented here; {@code
 * Boot3FileIndirectionEnvironmentPostProcessor} takes its place there.
 */
public final class FileIndirectionEnvironmentPostProcessor implements EnvironmentPostProcessor, Ordered {

    /**
     * One position after {@link ConfigDataEnvironmentPostProcessor}, so every config-data source is
     * already loaded and this layer outranks all of them.
     */
    public static final int ORDER = FileIndirection.ORDER;

    /**
     * Creates the post-processor. Spring instantiates it from {@code META-INF/spring.factories}.
     */
    public FileIndirectionEnvironmentPostProcessor() {
        // Stateless: everything it reads comes from the environment passed to each call.
    }

    @Override
    public int getOrder() {
        return ORDER;
    }

    @Override
    public void postProcessEnvironment(final ConfigurableEnvironment environment, final SpringApplication application) {
        FileIndirection.apply(environment);
    }
}
