import com.ricemath.xprecfft.ComplexDouble;
import com.ricemath.xprecfft.Deconvolution;
import com.ricemath.xprecfft.DoubleDouble;
import com.ricemath.xprecfft.Uncertain;
import com.ricemath.xprecfft.XprecFft;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.HashMap;
import java.util.Map;

/** Replays the fixtures of tests/fixtures/values.tsv and the uncertainty cases. */
public final class ReplayTest {
    private ReplayTest() { }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(final String[] args) throws Exception {
        final int count = replay(Support.reference());
        scalars();
        uncertainty(Support.reference());
        System.out.println("ReplayTest PASS (" + count + " transform fixtures)");
    }

    static BigDecimal exact(final double hi, final double lo) {
        return new BigDecimal(hi).add(new BigDecimal(lo));
    }

    private static void scalars() throws Exception {
        int checked = 0;
        for (final String[] row : Support.fixtures()) {
            final String name = row[0];
            DoubleDouble value;
            if (name.equals("unit")) {
                final String[] kn = row[1].split(";");
                final ComplexDouble u = XprecFft.unit(Long.parseLong(kn[0]), Long.parseLong(kn[1]));
                final double[] want = Support.nums(row[3]);
                near(u.re(), want[0], want[1], row[4], row[1]);
                near(u.im(), want[2], want[3], row[4], row[1]);
                checked++;
                continue;
            }
            if (!java.util.Set.of("add", "sub", "mul", "div", "sqrt").contains(name)) {
                continue;
            }
            final double[] p = Support.nums(row[1]);
            final DoubleDouble a = new DoubleDouble(p[0], p[1]);
            switch (name) {
                case "add": value = XprecFft.add(a, new DoubleDouble(p[2], p[3])); break;
                case "sub": value = XprecFft.sub(a, new DoubleDouble(p[2], p[3])); break;
                case "mul": value = XprecFft.mul(a, new DoubleDouble(p[2], p[3])); break;
                case "div": value = XprecFft.div(a, new DoubleDouble(p[2], p[3])); break;
                case "sqrt": value = XprecFft.sqrt(a); break;
                default: continue;
            }
            final double[] want = Support.nums(row[3]);
            near(value, want[0], want[1], row[4], row[1]);
            checked++;
        }
        Support.check(checked >= 470, "scalar fixtures checked: " + checked);
    }

    private static void near(final DoubleDouble value, final double hi, final double lo,
                             final String scale, final String label) {
        final BigDecimal gap = exact(value.hi(), value.lo()).subtract(exact(hi, lo)).abs();
        // The limit is scale * 2^-100, as for the other bindings.
        final BigDecimal limit = new BigDecimal(Double.parseDouble(scale)).divide(
            new BigDecimal(BigInteger.ONE.shiftLeft(100)));
        Support.check(gap.compareTo(limit) <= 0, "fixture " + label);
    }

    private static double[][] pairs(final String text, final int width) {
        final double[] all = Support.nums(text);
        final double[][] out = new double[all.length / width][];
        for (int i = 0; i < out.length; i++) {
            out[i] = Support.slice(all, i * width, (i + 1) * width);
        }
        return out;
    }

    private static double[] flat(final String text) {
        return Support.nums(text);
    }

    static int replay(final Map<String, String> reference) throws Exception {
        final Map<String, Integer> counter = new HashMap<>();
        int total = 0;
        for (final String[] row : Support.fixtures()) {
            final String name = row[0];
            final String[] a = row[1].split(";");
            final double[] got;
            switch (name) {
                case "dft": got = XprecFft.fft(flat(a[1]), Integer.parseInt(a[0])); break;
                case "rfft": got = XprecFft.rfft(flat(a[0])); break;
                case "convolve": got = XprecFft.convolve(flat(a[0]), flat(a[1])); break;
                case "czt":
                    got = XprecFft.czt(flat(a[3]), Double.parseDouble(a[0]),
                        Double.parseDouble(a[1]), Integer.parseInt(a[2]));
                    break;
                case "deconvolve": {
                    final Deconvolution d = XprecFft.deconvolve(flat(a[0]), flat(a[1]));
                    got = Support.concat(d.values(), new double[] {d.factor()});
                    break;
                }
                default: continue;
            }
            final int index = counter.merge(name, 1, Integer::sum) - 1;
            Support.check(Support.bits(got).equals(reference.get(name + "#" + index)),
                "fixture " + name + " " + index);
            total++;
        }
        Support.check(total >= 40, "transform fixtures replayed: " + total);
        return total;
    }

    private static void uncertainty(final Map<String, String> reference) {
        for (final int[] c : new int[][] {{6, 0}, {5, 0}, {4, 1}}) {
            final int n = c[0];
            final boolean one = c[1] == 1;
            final double[] x = Support.complexSamples(n);
            final double[] std = one ? new double[] {0.125, 0.25} : new double[2 * n];
            for (int i = 0; !one && i < n; i++) {
                std[2 * i] = Support.sd(i);
                std[2 * i + 1] = Support.sd(i + 3);
            }
            for (int d = 0; d < 2; d++) {
                final int direction = d == 0 ? -1 : 1;
                final Uncertain u = XprecFft.fftU(x, direction, std);
                Support.check(Support.bits(Support.concat(u.values(), u.variances()))
                    .equals(reference.get("fft_u#" + (n * 10 + d))), "fft_u " + n + " " + d);
                Support.check(Support.bits(u.values()).equals(Support.bits(XprecFft.fft(x, direction))),
                    "fft_u values");
            }
            final double[] stdReal = one ? new double[] {0.125} : new double[n];
            for (int i = 0; !one && i < n; i++) {
                stdReal[i] = Support.sd(i);
            }
            final Uncertain r = XprecFft.rfftU(Support.realSamples(n, 2), stdReal);
            Support.check(Support.bits(Support.concat(r.values(), r.variances()))
                .equals(reference.get("rfft_u#" + n)), "rfft_u " + n);
            final Uncertain z = XprecFft.cztU(x, 0.125, 0.0625, 7, std);
            Support.check(Support.bits(Support.concat(z.values(), z.variances()))
                .equals(reference.get("czt_u#" + n)), "czt_u " + n);
            final Uncertain zero = XprecFft.fftU(x, -1, new double[] {0.0, 0.0});
            for (final double v : zero.variances()) {
                Support.check(v == 0.0, "zero uncertainty gives zero variance");
            }
        }
        final double[] sa = new double[5];
        for (int i = 0; i < 5; i++) {
            sa[i] = Support.sd(i);
        }
        final Uncertain cv = XprecFft.convolveU(Support.realSamples(5, 3), Support.realSamples(3, 4),
            sa, new double[] {0.0625});
        final double[] cw = Support.floats(reference.get("convolve_u#0"));
        Support.check(Support.bits(cv.values()).equals(Support.bits(Support.slice(cw, 0, 14))),
            "convolve_u values");
        Support.check(Support.bits(cv.variances()).equals(Support.bits(Support.slice(cw, 14, cw.length))),
            "convolve_u variances");
        final double[] sy = new double[6];
        for (int i = 0; i < 6; i++) {
            sy[i] = Support.sd(i);
        }
        final double[] h = {4, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0};
        final Deconvolution dc = XprecFft.deconvolveU(Support.realSamples(6, 5), h, sy);
        final double[] dw = Support.floats(reference.get("deconvolve_u#0"));
        Support.check(Support.bits(dc.values()).equals(Support.bits(Support.slice(dw, 0, 12))),
            "deconvolve_u values");
        Support.check(Support.bits(dc.variances()).equals(Support.bits(Support.slice(dw, 12, 18))),
            "deconvolve_u variances");
        Support.check(Support.bits(dc.factor()).equals(Support.bits(Support.slice(dw, 18, dw.length))),
            "deconvolve_u factor");
    }
}
