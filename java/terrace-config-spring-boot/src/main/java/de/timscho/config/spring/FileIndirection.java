package de.timscho.config.spring;

import java.io.IOException;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Optional;
import org.jetbrains.annotations.Blocking;
import org.springframework.boot.context.config.ConfigDataEnvironmentPostProcessor;
import org.springframework.core.env.ConfigurableEnvironment;
import org.springframework.core.env.EnumerablePropertySource;
import org.springframework.core.env.MapPropertySource;
import org.springframework.core.env.MutablePropertySources;
import org.springframework.core.env.PropertySource;
import org.springframework.core.env.StandardEnvironment;

/**
 * The {@code _FILE} indirection itself, apart from the post-processor interface that runs it. Spring
 * Boot 3 and Spring Boot 4.2 share no such interface, so each has a post-processor of its own and
 * both call {@link #apply(ConfigurableEnvironment)}.
 */
final class FileIndirection {

    /**
     * One position after {@link ConfigDataEnvironmentPostProcessor}, so {@code application.yml},
     * profile-specific files and every other config-data source are already loaded, and so {@code
     * addFirst} below outranks all of them, not just the ones registered earlier.
     */
    static final int ORDER = ConfigDataEnvironmentPostProcessor.ORDER + 1;

    private static final String PROPERTY_SOURCE_NAME = "terraceFileIndirection";

    private FileIndirection() {}

    /**
     * Adds the values {@code environment}'s {@code _FILE} variables name, or nothing when it has none.
     */
    static void apply(final ConfigurableEnvironment environment) {
        final MutablePropertySources sources = environment.getPropertySources();
        final PropertySource<?> systemEnvironment =
                sources.get(StandardEnvironment.SYSTEM_ENVIRONMENT_PROPERTY_SOURCE_NAME);
        if (!(systemEnvironment instanceof EnumerablePropertySource<?> enumerable)) {
            return;
        }

        final SpringDialect dialect = SpringDialect.standard();
        final Map<String, Object> resolved = new LinkedHashMap<>();
        for (final String name : enumerable.getPropertyNames()) {
            final Optional<String> target = dialect.indirectionTarget(name);
            if (target.isEmpty()) {
                continue;
            }
            final Object value = enumerable.getProperty(name);
            if (!(value instanceof String pathText) || pathText.isBlank()) {
                continue;
            }
            final String fileValue = readValue(name, Path.of(pathText));
            resolved.put(dialect.propertyName(target.get()), fileValue);
        }

        if (!resolved.isEmpty()) {
            sources.addFirst(new MapPropertySource(PROPERTY_SOURCE_NAME, resolved));
        }
    }

    /**
     * The contents of one value file, minus trailing line terminators: only {@code \r}/{@code \n},
     * never spaces or tabs, since a trailing space can be a real character of a real credential.
     */
    @Blocking
    private static String readValue(final String envName, final Path path) {
        final byte[] bytes;
        try {
            bytes = Files.readAllBytes(path);
        } catch (IOException e) {
            throw new FileIndirectionException(
                    envName + " names " + path + ", which could not be read: " + e.getMessage(), e);
        }
        final String text = decodeStrictUtf8(envName, path, bytes);
        int end = text.length();
        while (end > 0 && (text.charAt(end - 1) == '\r' || text.charAt(end - 1) == '\n')) {
            end--;
        }
        return text.substring(0, end);
    }

    private static String decodeStrictUtf8(final String envName, final Path path, final byte[] bytes) {
        try {
            return StandardCharsets.UTF_8
                    .newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(java.nio.ByteBuffer.wrap(bytes))
                    .toString();
        } catch (CharacterCodingException e) {
            throw new FileIndirectionException(envName + " names " + path + ", which is not valid UTF-8", e);
        }
    }
}
