// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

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
import java.nio.file.attribute.PosixFilePermissions;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** The loader of the C library and the one place that calls it. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.ht-hx.lib";
    static final String ENVIRONMENT = "RICEMATH_HT_HX_LIB";
    static final String LIBRARY = "ricemath_ht_hx_capi";

    private static final long DETAIL_SIZE = 208L;
    private static final long DETAIL_FIELD = 48L;
    private static final long DETAIL_REASON = 80L;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP =
            open(System.getProperty(PROPERTY), System.getenv(ENVIRONMENT));
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES =
            new ConcurrentHashMap<>();

    private Native() {}

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    /** Finds the library by the four ways of the loader. */
    static SymbolLookup open(String property, String environment) {
        String file = fileName();
        if (property != null && !property.isEmpty()) {
            return fromPath(Path.of(property), PROPERTY + " names " + property);
        }
        if (environment != null && !environment.isEmpty()) {
            return fromPath(Path.of(environment), ENVIRONMENT + " names " + environment);
        }
        String platform = platform();
        SymbolLookup packed = unpack(platform, file);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
            throw new HtHxException(
                    ErrorKind.LIBRARY_NOT_FOUND,
                    "cannot find the native library "
                            + file
                            + " for platform "
                            + platform
                            + ": set the system property "
                            + PROPERTY
                            + " or the environment variable "
                            + ENVIRONMENT
                            + " to the full path of "
                            + file);
        }
    }

    private static SymbolLookup fromPath(Path path, String origin) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
            throw new HtHxException(
                    ErrorKind.LIBRARY_NOT_FOUND,
                    "cannot load the native library ("
                            + origin
                            + "): the system property "
                            + PROPERTY
                            + " or the environment variable "
                            + ENVIRONMENT
                            + " must name the file "
                            + fileName());
        }
    }

    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.startsWith("linux")) {
            os = "linux";
        } else if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        }
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static SymbolLookup unpack(String platform, String file) {
        String resource = "/native/" + platform + "/" + file;
        Path directory = null;
        Path target = null;
        Arena arena = Arena.ofShared();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                arena.close();
                return null;
            }
            if (Path.of(System.getProperty("java.io.tmpdir")).getFileSystem()
                    .supportedFileAttributeViews().contains("posix")) {
                directory = Files.createTempDirectory("ricemath-ht-hx-",
                        PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rwx------")));
            } else {
                directory = Files.createTempDirectory("ricemath-ht-hx-");
            }
            target = directory.resolve(file);
            Files.copy(in, target);
            SymbolLookup lookup = SymbolLookup.libraryLookup(target, arena);
            Path extracted = target;
            Path folder = directory;
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close(); // Unload before removing the DLL on Windows.
                cleanup(extracted, folder);
            }, "ricemath-ht-hx-cleanup"));
            return lookup;
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            arena.close();
            cleanup(target, directory);
            throw new HtHxException(ErrorKind.LIBRARY_NOT_FOUND,
                    "cannot extract or load " + resource + "; set the system property " + PROPERTY
                            + " to a native library path (" + error.getMessage() + ")");
        }
    }

    private static void cleanup(Path file, Path directory) {
        try {
            if (file != null) {
                Files.deleteIfExists(file);
            }
            if (directory != null) {
                Files.deleteIfExists(directory);
            }
        } catch (IOException ignored) {
            // Shutdown cleanup is best effort when the operating system retains a library handle.
        }
    }

    static String version() {
        MethodHandle handle =
                HANDLES.computeIfAbsent(
                        "rm_hx_version",
                        name ->
                                LINKER.downcallHandle(
                                        symbol(name), FunctionDescriptor.of(ValueLayout.ADDRESS)));
        try {
            MemorySegment text = (MemorySegment) handle.invoke();
            return text.reinterpret(256L).getString(0L);
        } catch (Throwable error) {
            throw rethrow(error);
        }
    }

    private static MemorySegment symbol(String name) {
        return LOOKUP.find(name)
                .orElseThrow(
                        () ->
                                new HtHxException(
                                        ErrorKind.LIBRARY_NOT_FOUND,
                                        "the native library has no function " + name));
    }

    private static RuntimeException rethrow(Throwable error) {
        if (error instanceof RuntimeException runtime) {
            return runtime;
        }
        if (error instanceof Error fatal) {
            throw fatal;
        }
        return new IllegalStateException(error);
    }

    private static MemoryLayout layoutOf(Object value) {
        if (value instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        }
        if (value instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        }
        return ValueLayout.JAVA_INT;
    }

    /** The raw result of one propagate call. */
    record Raw(double[] values, double[] stdDevs, int[] notes, double[] gradient, String[] noteText) {}

    /** Calls a function that ends in _propagate (double form); corr is row-major or null. */
    static Raw propagate(
            String name, Object[] lead, Object[] trail, double[] value, double[] stdDev, double[] corr, int outputs) {
        int n = value.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment c =
                    corr == null ? MemorySegment.NULL : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, corr);
            MemorySegment outValue = arena.allocate(8L * outputs, 8L);
            MemorySegment outStd = arena.allocate(8L * outputs, 8L);
            MemorySegment outNote = arena.allocate(4L * outputs, 8L);
            MemorySegment outGrad = arena.allocate(8L * outputs * n, 8L);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8L);
            int fixed = lead.length;
            MemoryLayout[] layouts = new MemoryLayout[fixed + 8 + trail.length];
            Object[] all = new Object[fixed + 8 + trail.length];
            for (int i = 0; i < fixed; i++) {
                layouts[i] = layoutOf(lead[i]);
                all[i] = lead[i];
            }
            // The C order is value, std_dev, corr, the trailing arguments, then the outputs and the detail.
            MemorySegment[] pointers = {v, s, c, outValue, outStd, outNote, outGrad, detail};
            int at = fixed;
            for (int i = 0; i < 8; i++) {
                if (i == 3) {
                    for (Object extra : trail) {
                        layouts[at] = layoutOf(extra);
                        all[at++] = extra;
                    }
                }
                layouts[at] = ValueLayout.ADDRESS;
                all[at++] = pointers[i];
            }
            MethodHandle handle =
                    HANDLES.computeIfAbsent(
                            name,
                            key ->
                                    LINKER.downcallHandle(
                                            symbol(key),
                                            FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)));
            int status;
            try {
                status = (int) handle.invokeWithArguments(all);
            } catch (Throwable error) {
                throw rethrow(error);
            }
            if (status != 0) {
                try (Call call = new Call(8L)) {
                    throw call.failure(status, detail);
                }
            }
            int[] notes = outNote.toArray(ValueLayout.JAVA_INT);
            String[] text = new String[outputs];
            MethodHandle noteText =
                    HANDLES.computeIfAbsent(
                            "rm_ht_hx_note_text",
                            key ->
                                    LINKER.downcallHandle(
                                            symbol(key),
                                            FunctionDescriptor.of(
                                                    ValueLayout.ADDRESS, ValueLayout.JAVA_INT)));
            for (int i = 0; i < outputs; i++) {
                try {
                    MemorySegment t = (MemorySegment) noteText.invoke(notes[i]);
                    text[i] = t.reinterpret(512L).getString(0L);
                } catch (Throwable error) {
                    throw rethrow(error);
                }
            }
            return new Raw(
                    outValue.toArray(ValueLayout.JAVA_DOUBLE),
                    outStd.toArray(ValueLayout.JAVA_DOUBLE),
                    notes,
                    outGrad.toArray(ValueLayout.JAVA_DOUBLE),
                    text);
        }
    }

    /** One call: a confined arena that holds the result and the error detail. */
    static final class Call implements AutoCloseable {
        private final Arena arena = Arena.ofConfined();
        private final MemorySegment out;
        private final MemorySegment detail;

        Call(long outSize) {
            out = arena.allocate(outSize, 8L);
            detail = arena.allocate(DETAIL_SIZE, 8L);
        }

        MemorySegment run(String name, Object... args) {
            MemoryLayout[] layouts = new MemoryLayout[args.length + 2];
            Object[] all = new Object[args.length + 2];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = layoutOf(args[i]);
                all[i] = args[i];
            }
            layouts[args.length] = ValueLayout.ADDRESS;
            layouts[args.length + 1] = ValueLayout.ADDRESS;
            all[args.length] = out;
            all[args.length + 1] = detail;
            MethodHandle handle =
                    HANDLES.computeIfAbsent(
                            name,
                            key ->
                                    LINKER.downcallHandle(
                                            symbol(key),
                                            FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)));
            int status;
            try {
                status = (int) handle.invokeWithArguments(all);
            } catch (Throwable error) {
                throw rethrow(error);
            }
            if (status != 0) {
                throw failure(status);
            }
            return out;
        }

        private HtHxException failure(int status) {
            return failure(status, detail);
        }

        HtHxException failure(int status, MemorySegment detail) {
            ErrorKind kind = ErrorKind.of(status & 255);
            int position = (status >> 8) - 1;
            int set = detail.get(ValueLayout.JAVA_INT, 4L);
            long[] counts = {-1, -1, -1};
            double[] values = {Double.NaN, Double.NaN};
            for (int i = 0; i < 3; i++) {
                if ((set & (1 << i)) != 0) {
                    counts[i] = detail.get(ValueLayout.JAVA_LONG, 8L + 8L * i);
                }
            }
            if ((set & 8) != 0) {
                values[0] = detail.get(ValueLayout.JAVA_DOUBLE, 32L);
            }
            if ((set & 16) != 0) {
                values[1] = detail.get(ValueLayout.JAVA_DOUBLE, 40L);
            }
            String field = detail.getString(DETAIL_FIELD);
            String reason = detail.getString(DETAIL_REASON);
            return new HtHxException(kind, position, field, reason, counts, values);
        }

        @Override
        public void close() {
            arena.close();
        }
    }
}
