package com.ricemath.gum;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;

/**
 * Upcalls of one call. An exception of a callback does not cross the C call: it is kept, the
 * callback then returns a value that stops the solve, and the exception is thrown again in Java.
 */
final class Callbacks {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final MethodHandles.Lookup LOOKUP = MethodHandles.lookup();
    private static final MemorySegment NO_CONTEXT = MemorySegment.NULL;

    private Throwable failure;
    private Model model;
    private ModelF32 modelF32;
    private TaylorModel taylor;
    private TaylorModelF32 taylorF32;
    private RandomSource random;
    private int outLength;

    MemorySegment context() {
        return NO_CONTEXT;
    }

    /** Throws the exception of a callback, if there was one. */
    void rethrow() {
        final Throwable f = failure;
        if (f instanceof RuntimeException r) {
            throw r;
        }
        if (f instanceof Error e) {
            throw e;
        }
    }

    private MemorySegment stub(final Arena arena, final String name, final MethodType type,
            final FunctionDescriptor descriptor) {
        try {
            final MethodHandle h = LOOKUP.findVirtual(Callbacks.class, name, type).bindTo(this);
            return LINKER.upcallStub(h, descriptor, arena);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    MemorySegment model(final Arena arena, final Model m) {
        if (m == null) {
            return MemorySegment.NULL;
        }
        model = m;
        return stub(arena, "model64", MethodType.methodType(double.class, MemorySegment.class, long.class,
                MemorySegment.class), FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS,
                        ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    MemorySegment modelF32(final Arena arena, final ModelF32 m) {
        if (m == null) {
            return MemorySegment.NULL;
        }
        modelF32 = m;
        return stub(arena, "model32", MethodType.methodType(float.class, MemorySegment.class, long.class,
                MemorySegment.class), FunctionDescriptor.of(ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS,
                        ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    MemorySegment taylor(final Arena arena, final TaylorModel m, final int length) {
        if (m == null) {
            return MemorySegment.NULL;
        }
        taylor = m;
        outLength = length;
        return stub(arena, "taylor64", MethodType.methodType(double.class, MemorySegment.class, long.class,
                MemorySegment.class, MemorySegment.class), FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE,
                        ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
    }

    MemorySegment taylorF32(final Arena arena, final TaylorModelF32 m, final int length) {
        if (m == null) {
            return MemorySegment.NULL;
        }
        taylorF32 = m;
        outLength = length;
        return stub(arena, "taylor32", MethodType.methodType(float.class, MemorySegment.class, long.class,
                MemorySegment.class, MemorySegment.class), FunctionDescriptor.of(ValueLayout.JAVA_FLOAT,
                        ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
    }

    MemorySegment random(final Arena arena, final RandomSource r) {
        if (r == null) {
            return MemorySegment.NULL;
        }
        random = r;
        return stub(arena, "random64", MethodType.methodType(long.class, MemorySegment.class),
                FunctionDescriptor.of(ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    /** Called from C. */
    double model64(final MemorySegment x, final long n, final MemorySegment ctx) {
        try {
            return model.apply(x.reinterpret(8 * n).toArray(ValueLayout.JAVA_DOUBLE));
        } catch (Throwable e) {
            failure = e;
            return Double.NaN;
        }
    }

    /** Called from C. */
    float model32(final MemorySegment x, final long n, final MemorySegment ctx) {
        try {
            return modelF32.apply(x.reinterpret(4 * n).toArray(ValueLayout.JAVA_FLOAT));
        } catch (Throwable e) {
            failure = e;
            return Float.NaN;
        }
    }

    /** Called from C. */
    double taylor64(final MemorySegment x, final long n, final MemorySegment ctx, final MemorySegment out) {
        try {
            final double[] o = new double[outLength];
            final double v = taylor.apply(x.reinterpret(8 * n).toArray(ValueLayout.JAVA_DOUBLE), o);
            MemorySegment.copy(o, 0, out.reinterpret(8L * outLength), ValueLayout.JAVA_DOUBLE, 0, outLength);
            return v;
        } catch (Throwable e) {
            failure = e;
            return Double.NaN;
        }
    }

    /** Called from C. */
    float taylor32(final MemorySegment x, final long n, final MemorySegment ctx, final MemorySegment out) {
        try {
            final float[] o = new float[outLength];
            final float v = taylorF32.apply(x.reinterpret(4 * n).toArray(ValueLayout.JAVA_FLOAT), o);
            MemorySegment.copy(o, 0, out.reinterpret(4L * outLength), ValueLayout.JAVA_FLOAT, 0, outLength);
            return v;
        } catch (Throwable e) {
            failure = e;
            return Float.NaN;
        }
    }

    /** Called from C. */
    long random64(final MemorySegment ctx) {
        try {
            return random.next();
        } catch (Throwable e) {
            failure = e;
            return 0L;
        }
    }
}
