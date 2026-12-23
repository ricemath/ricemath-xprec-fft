import com.ricemath.xprecfft.ComplexDouble;
import com.ricemath.xprecfft.DoubleDouble;
import com.ricemath.xprecfft.Variance;
import com.ricemath.xprecfft.XprecFft;
import com.ricemath.xprecfft.XprecFftException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Checks the errors, the unit and the scratch functions, and four threads. */
public final class ErrorTest {
    private ErrorTest() { }

    private static XprecFftException expect(final Runnable call, final XprecFftException.Kind kind,
                                            final String name) {
        try {
            call.run();
        } catch (XprecFftException error) {
            Support.check(error.kind() == kind, "kind " + error.kind() + " for " + name);
            Support.check(error.argument().equals(name), "name " + error.argument());
            Support.check(!error.reason().isEmpty(), "reason");
            return error;
        }
        throw new AssertionError("no error for " + name);
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(final String[] args) throws Exception {
        final XprecFftException.Kind invalid = XprecFftException.Kind.INVALID_INPUT;
        expect(() -> XprecFft.unit(1, 0), invalid, "n");
        expect(() -> XprecFft.sqrt(new DoubleDouble(-1.0, 0.0)), invalid, "value");
        expect(() -> XprecFft.fftScratchLen(0), invalid, "n");
        expect(() -> XprecFft.fft(new double[0], -1), invalid, "n");
        expect(() -> XprecFft.fft(new double[] {1, 0, 0, 0, 0, 0, 0, 0}, 0), invalid, "direction");
        expect(() -> XprecFft.fft(new double[] {1, 0, 0}, -1), XprecFftException.Kind.LENGTH, "x");
        expect(() -> XprecFft.fft(new double[] {Double.NaN, 0, 0, 0}, -1), invalid, "x");
        expect(() -> XprecFft.fftU(new double[] {1, 0, 0, 0}, -1, new double[] {-1, 0}), invalid,
            "std_dev");
        expect(() -> XprecFft.convolveU(new double[] {1, 0}, new double[] {1, 0},
            new double[] {-1}, new double[] {0}), invalid, "std_dev_a");
        expect(() -> XprecFft.convolveU(new double[] {1, 0}, new double[] {1, 0},
            new double[] {0}, new double[] {-1}), invalid, "std_dev_b");
        expect(() -> XprecFft.unit(-1, 4), XprecFftException.Kind.OVERFLOW, "k");
        expect(() -> XprecFft.amplitudePhaseUncertainty(
            new ComplexDouble(new DoubleDouble(0, 0), new DoubleDouble(0, 0)),
            new Variance(1, 1, 0)), invalid, "variance");
        // The process still works after the errors.
        final ComplexDouble quarter = XprecFft.unit(1, 4);
        Support.check(Math.abs(quarter.im().hi() - 1.0) < 1e-30, "unit(1, 4) = i");
        Support.check(XprecFft.fftScratchLen(8) > 0, "scratch length");
        Support.check(XprecFft.isFinite(XprecFft.create(1.0, 1e-20)), "is_finite");
        Support.check(XprecFft.hi(XprecFft.fromDouble(2.5)) == 2.5, "hi");
        Support.check(XprecFft.lo(XprecFft.neg(XprecFft.create(1.0, 1e-20))) == -1e-20, "lo");
        final var polar = XprecFft.amplitudePhaseUncertainty(
            new ComplexDouble(new DoubleDouble(3, 0), new DoubleDouble(4, 0)),
            new Variance(0.01, 0.01, 0));
        Support.check(Math.abs(polar.amplitude() - 0.1) < 1e-12, "amplitude uncertainty");
        Support.check(Math.abs(polar.phase() - 0.02) < 1e-12, "phase uncertainty");
        threads();
        System.out.println("ErrorTest PASS");
    }

    private static void threads() throws Exception {
        final Support support = null;
        Support.check(support == null, "no state");
        final double[] x = Support.complexSamples(12);
        final String want = Support.bits(XprecFft.fft(x, -1));
        final ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            final List<Future<Boolean>> results = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                final Callable<Boolean> job = () -> {
                    for (int i = 0; i < 200; i++) {
                        if (!Support.bits(XprecFft.fft(x, -1)).equals(want)) {
                            return false;
                        }
                    }
                    return true;
                };
                results.add(pool.submit(job));
            }
            for (final Future<Boolean> result : results) {
                Support.check(result.get(), "thread result differs");
            }
        } finally {
            pool.shutdown();
        }
    }
}
