package com.ricemath.gum;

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
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** The link to the C library: the loader, the calls and the decoding of errors. */
final class Native {
    static final String PROPERTY = "ricemath.gum.lib";
    static final String ENVIRONMENT = "RICEMATH_GUM_LIB";
    static final long DETAIL_SIZE = 208;
    private static final String LIBRARY = "ricemath_gum_capi";
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {
    }

    private static SymbolLookup load() {
        final String osName = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        final String os = osName.startsWith("windows") ? "windows"
                : osName.startsWith("mac") ? "macos" : osName.equals("linux") ? "linux" : osName;
        final String archName = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        final String arch = switch (archName) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> archName;
        };
        final String platform = os + "-" + arch;
        final String expected = os.equals("windows") ? LIBRARY + ".dll"
                : "lib" + LIBRARY + (os.equals("macos") ? ".dylib" : ".so");
        final List<String> tried = new ArrayList<>();
        final String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            tried.add("system property " + PROPERTY + " = " + property);
            final Optional<SymbolLookup> found = open(Path.of(property));
            if (found.isPresent()) {
                return found.get();
            }
        }
        final String environment = System.getenv(ENVIRONMENT);
        if (environment != null && !environment.isEmpty()) {
            tried.add("environment variable " + ENVIRONMENT + " = " + environment);
            final Optional<SymbolLookup> found = open(Path.of(environment));
            if (found.isPresent()) {
                return found.get();
            }
        }
        final String resource = "/native/" + platform + "/" + expected;
        tried.add("jar resource " + resource);
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                return unpack(in, expected);
            }
        } catch (IOException | IllegalArgumentException e) {
            tried.add("jar extraction (" + e.getMessage() + ")");
        }
        try {
            return SymbolLookup.libraryLookup(expected, Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("system library path");
        }
        throw new UnsatisfiedLinkError("ricemath-gum: cannot load the C library for "
                + platform + ". Set the system property "
                + PROPERTY + " (or the environment variable " + ENVIRONMENT + ") to the path of the file "
                + expected + ". Tried: " + String.join("; ", tried));
    }

    private static SymbolLookup unpack(final InputStream in, final String expected) throws IOException {
        final Path dir = Files.createTempDirectory("ricemath-gum-");
        final Path file = dir.resolve(expected);
        final Arena arena = Arena.ofShared();
        try {
            Files.copy(in, file);
            final SymbolLookup lookup = SymbolLookup.libraryLookup(file, arena);
            // Unload first so Windows permits deletion of the DLL. This arena owns the handle.
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close();
                cleanup(file, dir);
            }, "ricemath-gum-cleanup"));
            return lookup;
        } catch (IOException | RuntimeException | Error e) {
            arena.close();
            cleanup(file, dir);
            throw e;
        }
    }

    private static void cleanup(final Path file, final Path dir) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
        } catch (IOException e) {
            // Retry at VM exit if another process still has the file open.
            dir.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }

    private static Optional<SymbolLookup> open(final Path path) {
        if (!Files.isRegularFile(path)) {
            return Optional.empty();
        }
        try {
            return Optional.of(SymbolLookup.libraryLookup(path, Arena.global()));
        } catch (IllegalArgumentException e) {
            return Optional.empty();
        }
    }

    private static MemoryLayout layout(final char c) {
        return switch (c) {
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'l' -> ValueLayout.JAVA_LONG;
            default -> ValueLayout.ADDRESS;
        };
    }

    private static MethodHandle handle(final String name, final String signature) {
        return HANDLES.computeIfAbsent(name, key -> {
            final MemoryLayout[] args = new MemoryLayout[signature.length()];
            for (int i = 0; i < args.length; i++) {
                args[i] = layout(signature.charAt(i));
            }
            final MemorySegment symbol = LOOKUP.find(key)
                    .orElseThrow(() -> new UnsatisfiedLinkError("ricemath-gum: symbol " + key + " is missing"));
            return LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
    }

    /** Calls a C function that returns a status. The signature has one letter for each argument. */
    static int call(final String name, final String signature, final Object... args) {
        try {
            return (int) handle(name, signature).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static String version() {
        return text("rm_gum_version", FunctionDescriptor.of(ValueLayout.ADDRESS));
    }

    static String errorKindName(final int code) {
        return text("rm_gum_error_kind_name",
                FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT), code);
    }

    private static String text(final String symbol, final FunctionDescriptor descriptor, final Object... args) {
        try {
            final MethodHandle h = LINKER.downcallHandle(LOOKUP.find(symbol).orElseThrow(), descriptor);
            final MemorySegment text = (MemorySegment) h.invokeWithArguments(args);
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static MemorySegment detail(final Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8);
    }

    static MemorySegment bytes(final Arena arena, final long size) {
        return arena.allocate(Math.max(size, 8), 8);
    }

    static MemorySegment in(final Arena arena, final double[] a) {
        return arena.allocateFrom(ValueLayout.JAVA_DOUBLE, a.length == 0 ? new double[1] : a);
    }

    static MemorySegment in(final Arena arena, final float[] a) {
        return arena.allocateFrom(ValueLayout.JAVA_FLOAT, a.length == 0 ? new float[1] : a);
    }

    static MemorySegment in(final Arena arena, final Distribution[] a) {
        final MemorySegment s = bytes(arena, 32L * a.length);
        for (int i = 0; i < a.length; i++) {
            s.set(ValueLayout.JAVA_DOUBLE, 32L * i, a[i].a());
            s.set(ValueLayout.JAVA_DOUBLE, 32L * i + 8, a[i].b());
            s.set(ValueLayout.JAVA_DOUBLE, 32L * i + 16, a[i].c());
            s.set(ValueLayout.JAVA_INT, 32L * i + 24, a[i].kind());
        }
        return s;
    }

    static MemorySegment in(final Arena arena, final DistributionF32[] a) {
        final MemorySegment s = bytes(arena, 16L * a.length);
        for (int i = 0; i < a.length; i++) {
            s.set(ValueLayout.JAVA_FLOAT, 16L * i, a[i].a());
            s.set(ValueLayout.JAVA_FLOAT, 16L * i + 4, a[i].b());
            s.set(ValueLayout.JAVA_FLOAT, 16L * i + 8, a[i].c());
            s.set(ValueLayout.JAVA_INT, 16L * i + 12, a[i].kind());
        }
        return s;
    }

    static MemorySegment in(final Arena arena, final Distribution d) {
        return in(arena, new Distribution[] {d});
    }

    static MemorySegment in(final Arena arena, final DistributionF32 d) {
        return in(arena, new DistributionF32[] {d});
    }

    static void copyBack(final MemorySegment s, final double[] a) {
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, a, 0, a.length);
    }

    static void copyBack(final MemorySegment s, final float[] a) {
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0, a, 0, a.length);
    }

    static int size(final int value, final String name) {
        if (value < 0) {
            throw new IllegalArgumentException(name + " must not be negative");
        }
        return value;
    }

    static McSummaryValues summary(final MemorySegment s, final long at) {
        return new McSummaryValues(s.get(ValueLayout.JAVA_DOUBLE, at), s.get(ValueLayout.JAVA_DOUBLE, at + 8),
                s.get(ValueLayout.JAVA_DOUBLE, at + 16), s.get(ValueLayout.JAVA_DOUBLE, at + 24),
                s.get(ValueLayout.JAVA_DOUBLE, at + 32), s.get(ValueLayout.JAVA_DOUBLE, at + 40));
    }

    static McSummaryValuesF32 summaryF32(final MemorySegment s, final long at) {
        return new McSummaryValuesF32(s.get(ValueLayout.JAVA_FLOAT, at), s.get(ValueLayout.JAVA_FLOAT, at + 4),
                s.get(ValueLayout.JAVA_FLOAT, at + 8), s.get(ValueLayout.JAVA_FLOAT, at + 12),
                s.get(ValueLayout.JAVA_FLOAT, at + 16), s.get(ValueLayout.JAVA_FLOAT, at + 20));
    }

    static McResult result(final MemorySegment s) {
        return new McResult(summary(s, 0), s.get(ValueLayout.JAVA_LONG, 48), s.get(ValueLayout.JAVA_LONG, 56),
                s.get(ValueLayout.JAVA_DOUBLE, 64));
    }

    static McResultF32 resultF32(final MemorySegment s) {
        return new McResultF32(summaryF32(s, 0), s.get(ValueLayout.JAVA_LONG, 24), s.get(ValueLayout.JAVA_LONG, 32),
                s.get(ValueLayout.JAVA_FLOAT, 40));
    }

    /** Throws the exception of a status that is not zero. */
    static void check(final int status, final MemorySegment detail) {
        if (status == 0) {
            return;
        }
        final int kind = status & 255;
        final int position = (status >>> 8) - 1;
        final int set = detail.get(ValueLayout.JAVA_INT, 4);
        final Long expected = (set & 1) != 0 ? Long.valueOf(detail.get(ValueLayout.JAVA_LONG, 8)) : null;
        final Long found = (set & 2) != 0 ? Long.valueOf(detail.get(ValueLayout.JAVA_LONG, 16)) : null;
        final Long index = (set & 4) != 0 ? Long.valueOf(detail.get(ValueLayout.JAVA_LONG, 24)) : null;
        final Double expectedValue = (set & 8) != 0 ? Double.valueOf(detail.get(ValueLayout.JAVA_DOUBLE, 32)) : null;
        final Double foundValue = (set & 16) != 0 ? Double.valueOf(detail.get(ValueLayout.JAVA_DOUBLE, 40)) : null;
        throw new GumException(ErrorKind.of(kind), position, text(detail, 48, 32), text(detail, 80, 128),
                expected, found, index, expectedValue, foundValue);
    }

    private static String text(final MemorySegment s, final long at, final long max) {
        long n = 0;
        while (n < max && s.get(ValueLayout.JAVA_BYTE, at + n) != 0) {
            n++;
        }
        final byte[] b = new byte[(int) n];
        MemorySegment.copy(s, ValueLayout.JAVA_BYTE, at, b, 0, (int) n);
        return new String(b, java.nio.charset.StandardCharsets.UTF_8);
    }
}
