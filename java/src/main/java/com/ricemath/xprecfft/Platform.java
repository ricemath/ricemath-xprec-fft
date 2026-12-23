package com.ricemath.xprecfft;

import java.util.Locale;
import java.util.Set;

/** The platform names of the jar: the folder {@code native/<os>-<arch>/} holds the C library. */
public final class Platform {
    private static final Set<String> SYSTEMS = Set.of("linux", "macos", "windows");
    private static final Set<String> ARCHITECTURES = Set.of("x86_64", "aarch64");

    private Platform() { }

    /**
     * Gives the os name of the jar for a Java {@code os.name} value.
     *
     * @param name the value of the property os.name
     * @return linux, macos, windows, or the lower-case name when it is not known
     */
    public static String system(final String name) {
        final String lower = name.toLowerCase(Locale.ROOT);
        if (lower.contains("linux")) {
            return "linux";
        }
        if (lower.contains("mac") || lower.contains("darwin")) {
            return "macos";
        }
        if (lower.contains("windows")) {
            return "windows";
        }
        return lower;
    }

    /**
     * Gives the architecture name of the jar for a Java {@code os.arch} value.
     *
     * @param name the value of the property os.arch
     * @return x86_64, aarch64, or the lower-case name when it is not known
     */
    public static String architecture(final String name) {
        final String lower = name.toLowerCase(Locale.ROOT);
        if (lower.equals("amd64") || lower.equals("x86_64") || lower.equals("x64")) {
            return "x86_64";
        }
        if (lower.equals("aarch64") || lower.equals("arm64")) {
            return "aarch64";
        }
        return lower;
    }

    /**
     * Gives the path of the library file inside the jar.
     *
     * @param system the os name
     * @param architecture the architecture name
     * @param file the file name of the library
     * @return the resource path, or null when the jar holds no library for the platform
     */
    public static String resource(final String system, final String architecture,
                                  final String file) {
        if (!SYSTEMS.contains(system) || !ARCHITECTURES.contains(architecture)) {
            return null;
        }
        return "/native/" + system + "-" + architecture + "/" + file;
    }

    /**
     * Gives the error text for a platform that the jar does not hold.
     *
     * @param system the os name
     * @param architecture the architecture name
     * @return a text that names the platform and the property of the loader
     */
    public static String unsupported(final String system, final String architecture) {
        return "The jar holds no C library for the platform " + system + "-" + architecture
            + ". Set the system property " + Native.PROPERTY + " (or the environment variable "
            + Native.ENVIRONMENT + ") to the path of the library file.";
    }
}
