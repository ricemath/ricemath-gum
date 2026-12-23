// Generated from capi/include/ricemath_gum.h. Each method calls one function of the C library.
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Gum;

/// <summary>The functions of the library. A method with a <c>float</c> form is the overload of the <c>double</c> form.</summary>
public static unsafe class Gum
{
    static Gum()
    {
        NativeLoader.Install();
    }

    /// <summary>The version text of the C library.</summary>
    public static string Version => Marshal.PtrToStringUTF8((IntPtr)Native.VersionText()) ?? string.Empty;

    /// <summary>Standard normal CDF.</summary>
    public static unsafe double NormalCdf(double z)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.NormalCdf(z, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float NormalCdf(float z)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.NormalCdfF32(z, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Standard normal quantile.</summary>
    public static unsafe double NormalQuantile(double p)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.NormalQuantile(p, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float NormalQuantile(float p)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.NormalQuantileF32(p, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Student t CDF.</summary>
    public static unsafe double StudentTCdf(double t, double nu)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.StudentTCdf(t, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float StudentTCdf(float t, float nu)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.StudentTCdfF32(t, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Student t quantile.</summary>
    public static unsafe double StudentTQuantile(double p, double nu)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.StudentTQuantile(p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float StudentTQuantile(float p, float nu)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.StudentTQuantileF32(p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Coverage factor.</summary>
    public static unsafe double CoverageFactor(double p, double nu)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactor(p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageFactor(float p, float nu)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactorF32(p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Expanded uncertainty.</summary>
    public static unsafe double ExpandedUncertainty(double uC, double p, double nu)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.ExpandedUncertainty(uC, p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float ExpandedUncertainty(float uC, float p, float nu)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.ExpandedUncertaintyF32(uC, p, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Coverage probability.</summary>
    public static unsafe double CoverageProbability(double k, double nu)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageProbability(k, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageProbability(float k, float nu)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageProbabilityF32(k, nu, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type B degrees of freedom.</summary>
    public static unsafe double TypeBDegreesOfFreedom(double relativeUncertainty)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBDegreesOfFreedom(relativeUncertainty, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBDegreesOfFreedom(float relativeUncertainty)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBDegreesOfFreedomF32(relativeUncertainty, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Combined standard uncertainty.</summary>
    public static unsafe double CombinedStandardUncertainty(ReadOnlySpan<double> c, ReadOnlySpan<double> u)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_u = u)
            {
                double d_u = default;
                double* a_u = p_u != null ? p_u : &d_u;
                int status = Native.CombinedStandardUncertainty(a_c, (nuint)c.Length, a_u, (nuint)u.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float CombinedStandardUncertainty(ReadOnlySpan<float> c, ReadOnlySpan<float> u)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_u = u)
            {
                float d_u = default;
                float* a_u = p_u != null ? p_u : &d_u;
                int status = Native.CombinedStandardUncertaintyF32(a_c, (nuint)c.Length, a_u, (nuint)u.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary>Combined uncertainty with correlations.</summary>
    public static unsafe double CombinedStandardUncertaintyCorrelated(ReadOnlySpan<double> c, ReadOnlySpan<double> u, ReadOnlySpan<double> r)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_u = u)
            {
                double d_u = default;
                double* a_u = p_u != null ? p_u : &d_u;
                fixed (double* p_r = r)
                {
                    double d_r = default;
                    double* a_r = p_r != null ? p_r : &d_r;
                    int status = Native.CombinedStandardUncertaintyCorrelated(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_r, (nuint)r.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float CombinedStandardUncertaintyCorrelated(ReadOnlySpan<float> c, ReadOnlySpan<float> u, ReadOnlySpan<float> r)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_u = u)
            {
                float d_u = default;
                float* a_u = p_u != null ? p_u : &d_u;
                fixed (float* p_r = r)
                {
                    float d_r = default;
                    float* a_r = p_r != null ? p_r : &d_r;
                    int status = Native.CombinedStandardUncertaintyCorrelatedF32(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_r, (nuint)r.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Combined uncertainty with covariances.</summary>
    public static unsafe double CombinedStandardUncertaintyCovariance(ReadOnlySpan<double> c, ReadOnlySpan<double> v)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_v = v)
            {
                double d_v = default;
                double* a_v = p_v != null ? p_v : &d_v;
                int status = Native.CombinedStandardUncertaintyCovariance(a_c, (nuint)c.Length, a_v, (nuint)v.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float CombinedStandardUncertaintyCovariance(ReadOnlySpan<float> c, ReadOnlySpan<float> v)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_v = v)
            {
                float d_v = default;
                float* a_v = p_v != null ? p_v : &d_v;
                int status = Native.CombinedStandardUncertaintyCovarianceF32(a_c, (nuint)c.Length, a_v, (nuint)v.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary>Effective degrees of freedom.</summary>
    public static unsafe double EffectiveDegreesOfFreedom(ReadOnlySpan<double> c, ReadOnlySpan<double> u, ReadOnlySpan<double> nu)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_u = u)
            {
                double d_u = default;
                double* a_u = p_u != null ? p_u : &d_u;
                fixed (double* p_nu = nu)
                {
                    double d_nu = default;
                    double* a_nu = p_nu != null ? p_nu : &d_nu;
                    int status = Native.EffectiveDegreesOfFreedom(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_nu, (nuint)nu.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float EffectiveDegreesOfFreedom(ReadOnlySpan<float> c, ReadOnlySpan<float> u, ReadOnlySpan<float> nu)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_u = u)
            {
                float d_u = default;
                float* a_u = p_u != null ? p_u : &d_u;
                fixed (float* p_nu = nu)
                {
                    float d_nu = default;
                    float* a_nu = p_nu != null ? p_nu : &d_nu;
                    int status = Native.EffectiveDegreesOfFreedomF32(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_nu, (nuint)nu.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Uniform value in the open unit interval.</summary>
    public static unsafe double UniformOpen(ulong bits)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.UniformOpen(bits, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float UniformOpenF32(ulong bits)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.UniformOpenF32(bits, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Summarize values, sorting them in place; buffers retain core mutations on error.</summary>
    public static unsafe McSummary McSummary(Span<double> values, double p)
    {
        McSummary result = default;
        NativeDetail detail = default;
        fixed (double* p_values = values)
        {
            double d_values = default;
            double* a_values = p_values != null ? p_values : &d_values;
            int status = Native.McSummary(a_values, (nuint)values.Length, p, &result, &detail);
            Errors.Check(status, in detail, null);
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe McSummaryF32 McSummary(Span<float> values, float p)
    {
        McSummaryF32 result = default;
        NativeDetail detail = default;
        fixed (float* p_values = values)
        {
            float d_values = default;
            float* a_values = p_values != null ? p_values : &d_values;
            int status = Native.McSummaryF32(a_values, (nuint)values.Length, p, &result, &detail);
            Errors.Check(status, in detail, null);
        }
        return result;
    }

    /// <summary>Draw one sample; unused distribution fields are ignored.</summary>
    public static unsafe double Sample(Distribution distribution, Func<ulong> rng)
    {
        ArgumentNullException.ThrowIfNull(rng);
        double result = default;
        NativeDetail detail = default;
        CallState state = new() { Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            int status = Native.Sample(&distribution, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, &result, &detail);
            Errors.Check(status, in detail, state);
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float Sample(DistributionF32 distribution, Func<ulong> rng)
    {
        ArgumentNullException.ThrowIfNull(rng);
        float result = default;
        NativeDetail detail = default;
        CallState state = new() { Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            int status = Native.SampleF32(&distribution, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, &result, &detail);
            Errors.Check(status, in detail, state);
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Propagate independent inputs through a C model; work buffers retain core mutations on error.</summary>
    public static unsafe McSummary MonteCarloFixed(Model model, ReadOnlySpan<Distribution> inputs, Func<ulong> rng, double p, Span<double> x, Span<double> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McSummary result = default;
        NativeDetail detail = default;
        CallState state = new() { Model = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (Distribution* p_inputs = inputs)
            {
                Distribution d_inputs = default;
                Distribution* a_inputs = p_inputs != null ? p_inputs : &d_inputs;
                fixed (double* p_x = x)
                {
                    double d_x = default;
                    double* a_x = p_x != null ? p_x : &d_x;
                    fixed (double* p_values = values)
                    {
                        double d_values = default;
                        double* a_values = p_values != null ? p_values : &d_values;
                        int status = Native.MonteCarloFixed((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double>)&Callbacks.Model, ctx, a_inputs, (nuint)inputs.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, a_x, (nuint)x.Length, a_values, (nuint)values.Length, &result, &detail);
                        Errors.Check(status, in detail, state);
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe McSummaryF32 MonteCarloFixed(ModelF32 model, ReadOnlySpan<DistributionF32> inputs, Func<ulong> rng, float p, Span<float> x, Span<float> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McSummaryF32 result = default;
        NativeDetail detail = default;
        CallState state = new() { ModelF32 = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (DistributionF32* p_inputs = inputs)
            {
                DistributionF32 d_inputs = default;
                DistributionF32* a_inputs = p_inputs != null ? p_inputs : &d_inputs;
                fixed (float* p_x = x)
                {
                    float d_x = default;
                    float* a_x = p_x != null ? p_x : &d_x;
                    fixed (float* p_values = values)
                    {
                        float d_values = default;
                        float* a_values = p_values != null ? p_values : &d_values;
                        int status = Native.MonteCarloFixedF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float>)&Callbacks.ModelF32, ctx, a_inputs, (nuint)inputs.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, a_x, (nuint)x.Length, a_values, (nuint)values.Length, &result, &detail);
                        Errors.Check(status, in detail, state);
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Propagate independent inputs through a C model; work buffers retain core mutations on error.</summary>
    public static unsafe McResult MonteCarloAdaptive(Model model, ReadOnlySpan<Distribution> inputs, Func<ulong> rng, double p, uint significantDigits, Span<double> x, Span<double> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McResult result = default;
        NativeDetail detail = default;
        CallState state = new() { Model = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (Distribution* p_inputs = inputs)
            {
                Distribution d_inputs = default;
                Distribution* a_inputs = p_inputs != null ? p_inputs : &d_inputs;
                fixed (double* p_x = x)
                {
                    double d_x = default;
                    double* a_x = p_x != null ? p_x : &d_x;
                    fixed (double* p_values = values)
                    {
                        double d_values = default;
                        double* a_values = p_values != null ? p_values : &d_values;
                        int status = Native.MonteCarloAdaptive((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double>)&Callbacks.Model, ctx, a_inputs, (nuint)inputs.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, significantDigits, a_x, (nuint)x.Length, a_values, (nuint)values.Length, &result, &detail);
                        Errors.Check(status, in detail, state);
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe McResultF32 MonteCarloAdaptive(ModelF32 model, ReadOnlySpan<DistributionF32> inputs, Func<ulong> rng, float p, uint significantDigits, Span<float> x, Span<float> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McResultF32 result = default;
        NativeDetail detail = default;
        CallState state = new() { ModelF32 = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (DistributionF32* p_inputs = inputs)
            {
                DistributionF32 d_inputs = default;
                DistributionF32* a_inputs = p_inputs != null ? p_inputs : &d_inputs;
                fixed (float* p_x = x)
                {
                    float d_x = default;
                    float* a_x = p_x != null ? p_x : &d_x;
                    fixed (float* p_values = values)
                    {
                        float d_values = default;
                        float* a_values = p_values != null ? p_values : &d_values;
                        int status = Native.MonteCarloAdaptiveF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float>)&Callbacks.ModelF32, ctx, a_inputs, (nuint)inputs.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, significantDigits, a_x, (nuint)x.Length, a_values, (nuint)values.Length, &result, &detail);
                        Errors.Check(status, in detail, state);
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Evaluate a dual callback for all input sensitivity coefficients.</summary>
    public static unsafe double SensitivityCoefficients(TaylorModel model, ReadOnlySpan<double> x, Span<double> c)
    {
        ArgumentNullException.ThrowIfNull(model);
        double result = default;
        NativeDetail detail = default;
        CallState state = new() { Taylor = model, Stride = 2 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (double* p_x = x)
            {
                double d_x = default;
                double* a_x = p_x != null ? p_x : &d_x;
                fixed (double* p_c = c)
                {
                    double d_c = default;
                    double* a_c = p_c != null ? p_c : &d_c;
                    int status = Native.SensitivityCoefficients((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double*, double>)&Callbacks.Taylor, ctx, a_x, (nuint)x.Length, a_c, (nuint)c.Length, &result, &detail);
                    Errors.Check(status, in detail, state);
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float SensitivityCoefficients(TaylorModelF32 model, ReadOnlySpan<float> x, Span<float> c)
    {
        ArgumentNullException.ThrowIfNull(model);
        float result = default;
        NativeDetail detail = default;
        CallState state = new() { TaylorF32 = model, Stride = 2 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (float* p_x = x)
            {
                float d_x = default;
                float* a_x = p_x != null ? p_x : &d_x;
                fixed (float* p_c = c)
                {
                    float d_c = default;
                    float* a_c = p_c != null ? p_c : &d_c;
                    int status = Native.SensitivityCoefficientsF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float*, float>)&Callbacks.TaylorF32, ctx, a_x, (nuint)x.Length, a_c, (nuint)c.Length, &result, &detail);
                    Errors.Check(status, in detail, state);
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Evaluate a jet callback, writing ten derivative fields in Rust field order.</summary>
    public static unsafe double MixedDerivatives(TaylorModel model, ReadOnlySpan<double> x, int i, int j)
    {
        ArgumentNullException.ThrowIfNull(model);
        nuint n_i = Errors.Count(i, "i");
        nuint n_j = Errors.Count(j, "j");
        double result = default;
        NativeDetail detail = default;
        CallState state = new() { Taylor = model, Stride = 10 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (double* p_x = x)
            {
                double d_x = default;
                double* a_x = p_x != null ? p_x : &d_x;
                int status = Native.MixedDerivatives((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double*, double>)&Callbacks.Taylor, ctx, a_x, (nuint)x.Length, n_i, n_j, &result, &detail);
                Errors.Check(status, in detail, state);
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float MixedDerivatives(TaylorModelF32 model, ReadOnlySpan<float> x, int i, int j)
    {
        ArgumentNullException.ThrowIfNull(model);
        nuint n_i = Errors.Count(i, "i");
        nuint n_j = Errors.Count(j, "j");
        float result = default;
        NativeDetail detail = default;
        CallState state = new() { TaylorF32 = model, Stride = 10 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (float* p_x = x)
            {
                float d_x = default;
                float* a_x = p_x != null ? p_x : &d_x;
                int status = Native.MixedDerivativesF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float*, float>)&Callbacks.TaylorF32, ctx, a_x, (nuint)x.Length, n_i, n_j, &result, &detail);
                Errors.Check(status, in detail, state);
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Coverage factor trapezoidal.</summary>
    public static unsafe double CoverageFactorTrapezoidal(double p, double beta)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactorTrapezoidal(p, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageFactorTrapezoidal(float p, float beta)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactorTrapezoidalF32(p, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Coverage probability trapezoidal.</summary>
    public static unsafe double CoverageProbabilityTrapezoidal(double k, double beta)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageProbabilityTrapezoidal(k, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageProbabilityTrapezoidal(float k, float beta)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageProbabilityTrapezoidalF32(k, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Coverage factor arcsine.</summary>
    public static unsafe double CoverageFactorArcsine(double p)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactorArcsine(p, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageFactorArcsine(float p)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageFactorArcsineF32(p, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type b rectangular.</summary>
    public static unsafe double TypeBRectangular(double halfWidth)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBRectangular(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBRectangular(float halfWidth)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBRectangularF32(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type b triangular.</summary>
    public static unsafe double TypeBTriangular(double halfWidth)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBTriangular(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBTriangular(float halfWidth)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBTriangularF32(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type b arcsine.</summary>
    public static unsafe double TypeBArcsine(double halfWidth)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBArcsine(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBArcsine(float halfWidth)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBArcsineF32(halfWidth, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type b trapezoidal.</summary>
    public static unsafe double TypeBTrapezoidal(double halfWidth, double beta)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBTrapezoidal(halfWidth, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBTrapezoidal(float halfWidth, float beta)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBTrapezoidalF32(halfWidth, beta, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Type b curvilinear trapezoidal.</summary>
    public static unsafe double TypeBCurvilinearTrapezoidal(double halfWidth, double d)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.TypeBCurvilinearTrapezoidal(halfWidth, d, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeBCurvilinearTrapezoidal(float halfWidth, float d)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.TypeBCurvilinearTrapezoidalF32(halfWidth, d, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Relative uncertainty power model.</summary>
    public static unsafe double RelativeUncertaintyPowerModel(ReadOnlySpan<double> p, ReadOnlySpan<double> x, ReadOnlySpan<double> u)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_p = p)
        {
            double d_p = default;
            double* a_p = p_p != null ? p_p : &d_p;
            fixed (double* p_x = x)
            {
                double d_x = default;
                double* a_x = p_x != null ? p_x : &d_x;
                fixed (double* p_u = u)
                {
                    double d_u = default;
                    double* a_u = p_u != null ? p_u : &d_u;
                    int status = Native.RelativeUncertaintyPowerModel(a_p, (nuint)p.Length, a_x, (nuint)x.Length, a_u, (nuint)u.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float RelativeUncertaintyPowerModel(ReadOnlySpan<float> p, ReadOnlySpan<float> x, ReadOnlySpan<float> u)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_p = p)
        {
            float d_p = default;
            float* a_p = p_p != null ? p_p : &d_p;
            fixed (float* p_x = x)
            {
                float d_x = default;
                float* a_x = p_x != null ? p_x : &d_x;
                fixed (float* p_u = u)
                {
                    float d_u = default;
                    float* a_u = p_u != null ? p_u : &d_u;
                    int status = Native.RelativeUncertaintyPowerModelF32(a_p, (nuint)p.Length, a_x, (nuint)x.Length, a_u, (nuint)u.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Type a covariance of means.</summary>
    public static unsafe double TypeACovarianceOfMeans(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_x = x)
        {
            double d_x = default;
            double* a_x = p_x != null ? p_x : &d_x;
            fixed (double* p_y = y)
            {
                double d_y = default;
                double* a_y = p_y != null ? p_y : &d_y;
                int status = Native.TypeACovarianceOfMeans(a_x, (nuint)x.Length, a_y, (nuint)y.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeACovarianceOfMeans(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_x = x)
        {
            float d_x = default;
            float* a_x = p_x != null ? p_x : &d_x;
            fixed (float* p_y = y)
            {
                float d_y = default;
                float* a_y = p_y != null ? p_y : &d_y;
                int status = Native.TypeACovarianceOfMeansF32(a_x, (nuint)x.Length, a_y, (nuint)y.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary>Type a correlation.</summary>
    public static unsafe double TypeACorrelation(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_x = x)
        {
            double d_x = default;
            double* a_x = p_x != null ? p_x : &d_x;
            fixed (double* p_y = y)
            {
                double d_y = default;
                double* a_y = p_y != null ? p_y : &d_y;
                int status = Native.TypeACorrelation(a_x, (nuint)x.Length, a_y, (nuint)y.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeACorrelation(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_x = x)
        {
            float d_x = default;
            float* a_x = p_x != null ? p_x : &d_x;
            fixed (float* p_y = y)
            {
                float d_y = default;
                float* a_y = p_y != null ? p_y : &d_y;
                int status = Native.TypeACorrelationF32(a_x, (nuint)x.Length, a_y, (nuint)y.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary>Coverage region probability; delegates to the core.</summary>
    public static unsafe double CoverageRegionProbability(double k, uint m)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageRegionProbability(k, m, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageRegionProbability(float k, uint m)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageRegionProbabilityF32(k, m, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Coverage region factor; delegates to the core.</summary>
    public static unsafe double CoverageRegionFactor(double p, uint m)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.CoverageRegionFactor(p, m, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float CoverageRegionFactor(float p, uint m)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.CoverageRegionFactorF32(p, m, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Uncertainty contributions; delegates to the core.</summary>
    public static unsafe double UncertaintyContributions(ReadOnlySpan<double> c, ReadOnlySpan<double> u, Span<double> contributions)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_u = u)
            {
                double d_u = default;
                double* a_u = p_u != null ? p_u : &d_u;
                fixed (double* p_contributions = contributions)
                {
                    double d_contributions = default;
                    double* a_contributions = p_contributions != null ? p_contributions : &d_contributions;
                    int status = Native.UncertaintyContributions(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_contributions, (nuint)contributions.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float UncertaintyContributions(ReadOnlySpan<float> c, ReadOnlySpan<float> u, Span<float> contributions)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_u = u)
            {
                float d_u = default;
                float* a_u = p_u != null ? p_u : &d_u;
                fixed (float* p_contributions = contributions)
                {
                    float d_contributions = default;
                    float* a_contributions = p_contributions != null ? p_contributions : &d_contributions;
                    int status = Native.UncertaintyContributionsF32(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_contributions, (nuint)contributions.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Contribution shares; delegates to the core.</summary>
    public static unsafe double ContributionShares(ReadOnlySpan<double> c, ReadOnlySpan<double> u, Span<double> contributions)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_u = u)
            {
                double d_u = default;
                double* a_u = p_u != null ? p_u : &d_u;
                fixed (double* p_contributions = contributions)
                {
                    double d_contributions = default;
                    double* a_contributions = p_contributions != null ? p_contributions : &d_contributions;
                    int status = Native.ContributionShares(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_contributions, (nuint)contributions.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float ContributionShares(ReadOnlySpan<float> c, ReadOnlySpan<float> u, Span<float> contributions)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_u = u)
            {
                float d_u = default;
                float* a_u = p_u != null ? p_u : &d_u;
                fixed (float* p_contributions = contributions)
                {
                    float d_contributions = default;
                    float* a_contributions = p_contributions != null ? p_contributions : &d_contributions;
                    int status = Native.ContributionSharesF32(a_c, (nuint)c.Length, a_u, (nuint)u.Length, a_contributions, (nuint)contributions.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Output covariance; delegates to the core.</summary>
    public static unsafe uint OutputCovariance(ReadOnlySpan<double> c, int m, ReadOnlySpan<double> v, Span<double> covariance)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (double* p_c = c)
        {
            double d_c = default;
            double* a_c = p_c != null ? p_c : &d_c;
            fixed (double* p_v = v)
            {
                double d_v = default;
                double* a_v = p_v != null ? p_v : &d_v;
                fixed (double* p_covariance = covariance)
                {
                    double d_covariance = default;
                    double* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    int status = Native.OutputCovariance(a_c, (nuint)c.Length, n_m, a_v, (nuint)v.Length, a_covariance, (nuint)covariance.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe uint OutputCovariance(ReadOnlySpan<float> c, int m, ReadOnlySpan<float> v, Span<float> covariance)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (float* p_c = c)
        {
            float d_c = default;
            float* a_c = p_c != null ? p_c : &d_c;
            fixed (float* p_v = v)
            {
                float d_v = default;
                float* a_v = p_v != null ? p_v : &d_v;
                fixed (float* p_covariance = covariance)
                {
                    float d_covariance = default;
                    float* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    int status = Native.OutputCovarianceF32(a_c, (nuint)c.Length, n_m, a_v, (nuint)v.Length, a_covariance, (nuint)covariance.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Output correlation; delegates to the core.</summary>
    public static unsafe uint OutputCorrelation(ReadOnlySpan<double> uY, int m, Span<double> correlation)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (double* p_uY = uY)
        {
            double d_uY = default;
            double* a_uY = p_uY != null ? p_uY : &d_uY;
            fixed (double* p_correlation = correlation)
            {
                double d_correlation = default;
                double* a_correlation = p_correlation != null ? p_correlation : &d_correlation;
                int status = Native.OutputCorrelation(a_uY, (nuint)uY.Length, n_m, a_correlation, (nuint)correlation.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe uint OutputCorrelation(ReadOnlySpan<float> uY, int m, Span<float> correlation)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (float* p_uY = uY)
        {
            float d_uY = default;
            float* a_uY = p_uY != null ? p_uY : &d_uY;
            fixed (float* p_correlation = correlation)
            {
                float d_correlation = default;
                float* a_correlation = p_correlation != null ? p_correlation : &d_correlation;
                int status = Native.OutputCorrelationF32(a_uY, (nuint)uY.Length, n_m, a_correlation, (nuint)correlation.Length, &result, &detail);
                Errors.Check(status, in detail, null);
            }
        }
        return result;
    }

    /// <summary>Type a evaluation; delegates to the core.</summary>
    public static unsafe double TypeAEvaluation(ReadOnlySpan<double> values)
    {
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_values = values)
        {
            double d_values = default;
            double* a_values = p_values != null ? p_values : &d_values;
            int status = Native.TypeAEvaluation(a_values, (nuint)values.Length, &result, &detail);
            Errors.Check(status, in detail, null);
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float TypeAEvaluation(ReadOnlySpan<float> values)
    {
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_values = values)
        {
            float d_values = default;
            float* a_values = p_values != null ? p_values : &d_values;
            int status = Native.TypeAEvaluationF32(a_values, (nuint)values.Length, &result, &detail);
            Errors.Check(status, in detail, null);
        }
        return result;
    }

    /// <summary>Gum validation; delegates to the core.</summary>
    public static unsafe double GumValidation(double y, double uExpanded, double low, double high, double uMc, uint significantDigits)
    {
        double result = default;
        NativeDetail detail = default;
        int status = Native.GumValidation(y, uExpanded, low, high, uMc, significantDigits, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary></summary>
    public static unsafe float GumValidation(float y, float uExpanded, float low, float high, float uMc, uint significantDigits)
    {
        float result = default;
        NativeDetail detail = default;
        int status = Native.GumValidationF32(y, uExpanded, low, high, uMc, significantDigits, &result, &detail);
        Errors.Check(status, in detail, null);
        return result;
    }

    /// <summary>Mc multivariate summary; delegates to the core.</summary>
    public static unsafe uint McMultivariateSummary(ReadOnlySpan<double> values, int m, Span<double> estimate, Span<double> covariance)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (double* p_values = values)
        {
            double d_values = default;
            double* a_values = p_values != null ? p_values : &d_values;
            fixed (double* p_estimate = estimate)
            {
                double d_estimate = default;
                double* a_estimate = p_estimate != null ? p_estimate : &d_estimate;
                fixed (double* p_covariance = covariance)
                {
                    double d_covariance = default;
                    double* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    int status = Native.McMultivariateSummary(a_values, (nuint)values.Length, n_m, a_estimate, (nuint)estimate.Length, a_covariance, (nuint)covariance.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe uint McMultivariateSummary(ReadOnlySpan<float> values, int m, Span<float> estimate, Span<float> covariance)
    {
        nuint n_m = Errors.Count(m, "m");
        uint result = default;
        NativeDetail detail = default;
        fixed (float* p_values = values)
        {
            float d_values = default;
            float* a_values = p_values != null ? p_values : &d_values;
            fixed (float* p_estimate = estimate)
            {
                float d_estimate = default;
                float* a_estimate = p_estimate != null ? p_estimate : &d_estimate;
                fixed (float* p_covariance = covariance)
                {
                    float d_covariance = default;
                    float* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    int status = Native.McMultivariateSummaryF32(a_values, (nuint)values.Length, n_m, a_estimate, (nuint)estimate.Length, a_covariance, (nuint)covariance.Length, &result, &detail);
                    Errors.Check(status, in detail, null);
                }
            }
        }
        return result;
    }

    /// <summary>Mc coverage region factor; delegates to the core.</summary>
    public static unsafe double McCoverageRegionFactor(ReadOnlySpan<double> values, int m, ReadOnlySpan<double> estimate, ReadOnlySpan<double> covariance, double p, Span<double> work)
    {
        nuint n_m = Errors.Count(m, "m");
        double result = default;
        NativeDetail detail = default;
        fixed (double* p_values = values)
        {
            double d_values = default;
            double* a_values = p_values != null ? p_values : &d_values;
            fixed (double* p_estimate = estimate)
            {
                double d_estimate = default;
                double* a_estimate = p_estimate != null ? p_estimate : &d_estimate;
                fixed (double* p_covariance = covariance)
                {
                    double d_covariance = default;
                    double* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    fixed (double* p_work = work)
                    {
                        double d_work = default;
                        double* a_work = p_work != null ? p_work : &d_work;
                        int status = Native.McCoverageRegionFactor(a_values, (nuint)values.Length, n_m, a_estimate, (nuint)estimate.Length, a_covariance, (nuint)covariance.Length, p, a_work, (nuint)work.Length, &result, &detail);
                        Errors.Check(status, in detail, null);
                    }
                }
            }
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float McCoverageRegionFactor(ReadOnlySpan<float> values, int m, ReadOnlySpan<float> estimate, ReadOnlySpan<float> covariance, float p, Span<float> work)
    {
        nuint n_m = Errors.Count(m, "m");
        float result = default;
        NativeDetail detail = default;
        fixed (float* p_values = values)
        {
            float d_values = default;
            float* a_values = p_values != null ? p_values : &d_values;
            fixed (float* p_estimate = estimate)
            {
                float d_estimate = default;
                float* a_estimate = p_estimate != null ? p_estimate : &d_estimate;
                fixed (float* p_covariance = covariance)
                {
                    float d_covariance = default;
                    float* a_covariance = p_covariance != null ? p_covariance : &d_covariance;
                    fixed (float* p_work = work)
                    {
                        float d_work = default;
                        float* a_work = p_work != null ? p_work : &d_work;
                        int status = Native.McCoverageRegionFactorF32(a_values, (nuint)values.Length, n_m, a_estimate, (nuint)estimate.Length, a_covariance, (nuint)covariance.Length, p, a_work, (nuint)work.Length, &result, &detail);
                        Errors.Check(status, in detail, null);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Second order standard uncertainty; delegates to the core.</summary>
    public static unsafe double SecondOrderStandardUncertainty(TaylorModel model, ReadOnlySpan<double> x, ReadOnlySpan<double> u)
    {
        ArgumentNullException.ThrowIfNull(model);
        double result = default;
        NativeDetail detail = default;
        CallState state = new() { Taylor = model, Stride = 10 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (double* p_x = x)
            {
                double d_x = default;
                double* a_x = p_x != null ? p_x : &d_x;
                fixed (double* p_u = u)
                {
                    double d_u = default;
                    double* a_u = p_u != null ? p_u : &d_u;
                    int status = Native.SecondOrderStandardUncertainty((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double*, double>)&Callbacks.Taylor, ctx, a_x, (nuint)x.Length, a_u, (nuint)u.Length, &result, &detail);
                    Errors.Check(status, in detail, state);
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float SecondOrderStandardUncertainty(TaylorModelF32 model, ReadOnlySpan<float> x, ReadOnlySpan<float> u)
    {
        ArgumentNullException.ThrowIfNull(model);
        float result = default;
        NativeDetail detail = default;
        CallState state = new() { TaylorF32 = model, Stride = 10 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (float* p_x = x)
            {
                float d_x = default;
                float* a_x = p_x != null ? p_x : &d_x;
                fixed (float* p_u = u)
                {
                    float d_u = default;
                    float* a_u = p_u != null ? p_u : &d_u;
                    int status = Native.SecondOrderStandardUncertaintyF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float*, float>)&Callbacks.TaylorF32, ctx, a_x, (nuint)x.Length, a_u, (nuint)u.Length, &result, &detail);
                    Errors.Check(status, in detail, state);
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Uncertainty budget; delegates to the core.</summary>
    public static unsafe double UncertaintyBudget(TaylorModel model, ReadOnlySpan<double> x, ReadOnlySpan<double> u, ReadOnlySpan<double> nu, ReadOnlySpan<double> r, double p, Span<double> c)
    {
        ArgumentNullException.ThrowIfNull(model);
        double result = default;
        NativeDetail detail = default;
        CallState state = new() { Taylor = model, Stride = 2 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (double* p_x = x)
            {
                double d_x = default;
                double* a_x = p_x != null ? p_x : &d_x;
                fixed (double* p_u = u)
                {
                    double d_u = default;
                    double* a_u = p_u != null ? p_u : &d_u;
                    fixed (double* p_nu = nu)
                    {
                        double d_nu = default;
                        double* a_nu = p_nu != null ? p_nu : &d_nu;
                        fixed (double* p_r = r)
                        {
                            double d_r = default;
                            double* a_r = p_r != null ? p_r : &d_r;
                            fixed (double* p_c = c)
                            {
                                double d_c = default;
                                double* a_c = p_c != null ? p_c : &d_c;
                                int status = Native.UncertaintyBudget((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double*, double>)&Callbacks.Taylor, ctx, a_x, (nuint)x.Length, a_u, (nuint)u.Length, a_nu, (nuint)nu.Length, a_r, (nuint)r.Length, p, a_c, (nuint)c.Length, &result, &detail);
                                Errors.Check(status, in detail, state);
                            }
                        }
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe float UncertaintyBudget(TaylorModelF32 model, ReadOnlySpan<float> x, ReadOnlySpan<float> u, ReadOnlySpan<float> nu, ReadOnlySpan<float> r, float p, Span<float> c)
    {
        ArgumentNullException.ThrowIfNull(model);
        float result = default;
        NativeDetail detail = default;
        CallState state = new() { TaylorF32 = model, Stride = 2 };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (float* p_x = x)
            {
                float d_x = default;
                float* a_x = p_x != null ? p_x : &d_x;
                fixed (float* p_u = u)
                {
                    float d_u = default;
                    float* a_u = p_u != null ? p_u : &d_u;
                    fixed (float* p_nu = nu)
                    {
                        float d_nu = default;
                        float* a_nu = p_nu != null ? p_nu : &d_nu;
                        fixed (float* p_r = r)
                        {
                            float d_r = default;
                            float* a_r = p_r != null ? p_r : &d_r;
                            fixed (float* p_c = c)
                            {
                                float d_c = default;
                                float* a_c = p_c != null ? p_c : &d_c;
                                int status = Native.UncertaintyBudgetF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float*, float>)&Callbacks.TaylorF32, ctx, a_x, (nuint)x.Length, a_u, (nuint)u.Length, a_nu, (nuint)nu.Length, a_r, (nuint)r.Length, p, a_c, (nuint)c.Length, &result, &detail);
                                Errors.Check(status, in detail, state);
                            }
                        }
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary>Monte carlo fixed correlated; delegates to the core.</summary>
    public static unsafe McSummary MonteCarloFixedCorrelated(Model model, ReadOnlySpan<double> mean, ReadOnlySpan<double> v, Func<ulong> rng, double p, Span<double> work, Span<double> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McSummary result = default;
        NativeDetail detail = default;
        CallState state = new() { Model = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (double* p_mean = mean)
            {
                double d_mean = default;
                double* a_mean = p_mean != null ? p_mean : &d_mean;
                fixed (double* p_v = v)
                {
                    double d_v = default;
                    double* a_v = p_v != null ? p_v : &d_v;
                    fixed (double* p_work = work)
                    {
                        double d_work = default;
                        double* a_work = p_work != null ? p_work : &d_work;
                        fixed (double* p_values = values)
                        {
                            double d_values = default;
                            double* a_values = p_values != null ? p_values : &d_values;
                            int status = Native.MonteCarloFixedCorrelated((void*)(delegate* unmanaged[Cdecl]<double*, nuint, void*, double>)&Callbacks.Model, ctx, a_mean, (nuint)mean.Length, a_v, (nuint)v.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, a_work, (nuint)work.Length, a_values, (nuint)values.Length, &result, &detail);
                            Errors.Check(status, in detail, state);
                        }
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }

    /// <summary></summary>
    public static unsafe McSummaryF32 MonteCarloFixedCorrelated(ModelF32 model, ReadOnlySpan<float> mean, ReadOnlySpan<float> v, Func<ulong> rng, float p, Span<float> work, Span<float> values)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(rng);
        McSummaryF32 result = default;
        NativeDetail detail = default;
        CallState state = new() { ModelF32 = model, Rng = rng };
        GCHandle handle = GCHandle.Alloc(state);
        try
        {
            void* ctx = (void*)GCHandle.ToIntPtr(handle);
            fixed (float* p_mean = mean)
            {
                float d_mean = default;
                float* a_mean = p_mean != null ? p_mean : &d_mean;
                fixed (float* p_v = v)
                {
                    float d_v = default;
                    float* a_v = p_v != null ? p_v : &d_v;
                    fixed (float* p_work = work)
                    {
                        float d_work = default;
                        float* a_work = p_work != null ? p_work : &d_work;
                        fixed (float* p_values = values)
                        {
                            float d_values = default;
                            float* a_values = p_values != null ? p_values : &d_values;
                            int status = Native.MonteCarloFixedCorrelatedF32((void*)(delegate* unmanaged[Cdecl]<float*, nuint, void*, float>)&Callbacks.ModelF32, ctx, a_mean, (nuint)mean.Length, a_v, (nuint)v.Length, (void*)(delegate* unmanaged[Cdecl]<void*, ulong>)&Callbacks.Rng, ctx, p, a_work, (nuint)work.Length, a_values, (nuint)values.Length, &result, &detail);
                            Errors.Check(status, in detail, state);
                        }
                    }
                }
            }
        }
        finally
        {
            handle.Free();
        }
        return result;
    }
}
