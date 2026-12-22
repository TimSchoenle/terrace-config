package de.timscho.config.spring;

import org.springframework.boot.SpringApplication;
import org.springframework.boot.env.EnvironmentPostProcessor;
import org.springframework.core.Ordered;
import org.springframework.core.env.ConfigurableEnvironment;

/**
 * {@link FileIndirectionEnvironmentPostProcessor} for Spring Boot 3, on the interface Spring Boot 4.2
 * removed. Compiled against Spring Boot 3 in its own source set for that reason.
 *
 * <p>Spring Boot 4.0 and 4.1 load both registrations. The second run resolves the same variables and
 * replaces the property source of the first, so the outcome is that of one run.
 */
final class Boot3FileIndirectionEnvironmentPostProcessor implements EnvironmentPostProcessor, Ordered {

    @Override
    public int getOrder() {
        return FileIndirection.ORDER;
    }

    @Override
    public void postProcessEnvironment(final ConfigurableEnvironment environment, final SpringApplication application) {
        FileIndirection.apply(environment);
    }
}
