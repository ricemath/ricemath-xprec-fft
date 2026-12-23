package com.ricemath.xprecfft;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** The calls into the C library. Each call uses its own confined arena. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.xprec-fft.lib";
    static final String ENVIRONMENT = "RICEMATH_XPREC_FFT_LIB";
    private static final String BASE = "ricemath_xprec_fft_capi";

    private static final MemoryLayout DD = MemoryLayout.structLayout(
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout CX = MemoryLayout.structLayout(DD, DD);
    private static final MemoryLayout VAR = MemoryLayout.structLayout(
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout DETAIL = MemoryLayout.structLayout(
        ValueLayout.JAVA_INT,
        MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE),
        MemoryLayout.sequenceLayout(128, ValueLayout.JAVA_BYTE));

    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() { }

    static String fileName() {
        return System.mapLibraryName(BASE);
    }

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Native.class) {
                found = lookup;
                if (found == null) {
                    found = load();
                    lookup = found;
                }
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        final String property = System.getProperty(PROPERTY);
        final String environment = System.getenv(ENVIRONMENT);
        try {
            if (property != null && !property.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(property), Arena.global());
            }
            if (environment != null && !environment.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(environment), Arena.global());
            }
            final Path packed = unpack();
            if (packed != null) {
                return SymbolLookup.libraryLookup(packed, Arena.global());
            }
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException | IOException error) {
            throw new IllegalStateException("Cannot load the C library " + fileName()
                + ". Set the system property " + PROPERTY + " or the environment variable "
                + ENVIRONMENT + " to the path of the file " + fileName() + ".", error);
        }
    }

    private static Path unpack() throws IOException {
        final String system = Platform.system(System.getProperty("os.name", ""));
        final String architecture = Platform.architecture(System.getProperty("os.arch", ""));
        final String resource = Platform.resource(system, architecture, fileName());
        try (InputStream in = resource == null ? null : Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                if (Native.class.getResource("/native/") != null) {
                    throw new IllegalStateException(Platform.unsupported(system, architecture));
                }
                return null;
            }
            final Path dir = Files.createTempDirectory("xprecfft");
            final Path file = dir.resolve(fileName());
            Files.copy(in, file);
            file.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
            return file;
        }
    }

    private static MemoryLayout layoutOf(final char c) {
        switch (c) {
            case 'D': return DD;
            case 'C': return CX;
            case 'V': return VAR;
            case 'P': return ValueLayout.ADDRESS;
            case 'L': return ValueLayout.JAVA_LONG;
            case 'I': return ValueLayout.JAVA_INT;
            case 'F': return ValueLayout.JAVA_DOUBLE;
            default: throw new IllegalArgumentException("signature " + c);
        }
    }

    private static MethodHandle handle(final String name, final String signature) {
        return HANDLES.computeIfAbsent(name, key -> {
            final MemoryLayout[] args = new MemoryLayout[signature.length() + 1];
            for (int i = 0; i < signature.length(); i++) {
                args[i] = layoutOf(signature.charAt(i));
            }
            args[signature.length()] = ValueLayout.ADDRESS;
            final MemorySegment symbol = lookup().find("rm_xprecfft_" + key).orElseThrow(
                () -> new IllegalStateException("The C library " + fileName()
                    + " has no function rm_xprecfft_" + key));
            return LINKER.downcallHandle(symbol,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
    }

    /**
     * Calls a C function. The signature has one letter for each argument but the last:
     * the error detail, which this method adds.
     */
    static void call(final Arena arena, final String name, final String signature,
                     final Object... arguments) {
        final MemorySegment detail = arena.allocate(DETAIL);
        final Object[] all = new Object[arguments.length + 1];
        System.arraycopy(arguments, 0, all, 0, arguments.length);
        all[arguments.length] = detail;
        final int status;
        try {
            status = (int) handle(name, signature).invokeWithArguments(all);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
        if (status != 0) {
            final int kind = detail.get(ValueLayout.JAVA_INT, 0);
            throw new XprecFftException(XprecFftException.kindOf(kind == 0 ? status : kind),
                text(detail, 4, 32), text(detail, 36, 128));
        }
    }

    private static String text(final MemorySegment detail, final long offset, final int size) {
        int end = 0;
        while (end < size && detail.get(ValueLayout.JAVA_BYTE, offset + end) != 0) {
            end++;
        }
        final byte[] bytes = new byte[end];
        MemorySegment.copy(detail, ValueLayout.JAVA_BYTE, offset, bytes, 0, end);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    static MemorySegment doubles(final Arena arena, final double... values) {
        return arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
    }

    static MemorySegment out(final Arena arena, final long doubles) {
        return arena.allocate(Math.multiplyExact(doubles, 8L), 8);
    }

    static double[] read(final MemorySegment segment) {
        return segment.toArray(ValueLayout.JAVA_DOUBLE);
    }

    static MemorySegment dd(final Arena arena, final DoubleDouble value) {
        return doubles(arena, value.hi(), value.lo());
    }

    static MemorySegment cx(final Arena arena, final ComplexDouble value) {
        return doubles(arena, value.re().hi(), value.re().lo(), value.im().hi(), value.im().lo());
    }
}
