import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Helpers that the test programs share. */
final class Support {
    private Support() { }

    static Path root() {
        return Path.of(System.getProperty("xprecfft.root", ".")).toAbsolutePath();
    }

    static void check(final boolean condition, final String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    static String bits(final double... values) {
        final StringBuilder text = new StringBuilder();
        for (int i = 0; i < values.length; i++) {
            if (i > 0) {
                text.append(',');
            }
            text.append(String.format("%016x", Double.doubleToRawLongBits(values[i])));
        }
        return text.toString();
    }

    static double[] floats(final String hex) {
        final String[] parts = hex.split(",");
        final double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.longBitsToDouble(Long.parseUnsignedLong(parts[i], 16));
        }
        return out;
    }

    static double[] concat(final double[] a, final double[] b) {
        final double[] out = new double[a.length + b.length];
        System.arraycopy(a, 0, out, 0, a.length);
        System.arraycopy(b, 0, out, a.length, b.length);
        return out;
    }

    static double[] slice(final double[] a, final int from, final int to) {
        return java.util.Arrays.copyOfRange(a, from, to);
    }

    /** Reads the results of the Rust reference program: name, index, hex bit patterns. */
    static Map<String, String> reference() throws IOException {
        final Map<String, String> map = new HashMap<>();
        for (final String line : Files.readAllLines(root().resolve(
            System.getProperty("xprecfft.reference", "target/java-reference.txt")))) {
            final String[] parts = line.split("\t");
            map.put(parts[0] + "#" + parts[1], parts[2]);
        }
        return map;
    }

    /** Returns the fixture rows without the two header lines. */
    static List<String[]> fixtures() throws IOException {
        final List<String> lines = Files.readAllLines(root().resolve("tests/fixtures/values.tsv"));
        return lines.subList(2, lines.size()).stream().map(l -> l.split("\t", -1)).toList();
    }

    static double[] nums(final String text) {
        final String[] parts = text.split(",");
        final double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    static double sample(final int i, final int k) {
        return ((i * 37 + k * 11 + 5) % 17) / 8.0 - 1.0;
    }

    static double sd(final int i) {
        return ((i * 5 + 3) % 7) / 16.0;
    }

    static double[] complexSamples(final int n) {
        final double[] x = new double[4 * n];
        for (int i = 0; i < n; i++) {
            x[4 * i] = sample(i, 0);
            x[4 * i + 2] = sample(i, 1);
        }
        return x;
    }

    static double[] realSamples(final int n, final int k) {
        final double[] x = new double[2 * n];
        for (int i = 0; i < n; i++) {
            x[2 * i] = sample(i, k);
        }
        return x;
    }
}
