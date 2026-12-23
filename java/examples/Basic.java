import com.ricemath.xprecfft.XprecFft;
import com.ricemath.xprecfft.XprecFftException;

public final class Basic {
    private Basic() { }

    public static void main(final String[] args) {
        final double[] a = {1.0, 0.0, 2.0, 0.0};
        final double[] b = {3.0, 0.0, 4.0, 0.0};
        final double[] c = XprecFft.convolve(a, b);
        System.out.println("convolve: " + c[0] + " " + c[2] + " " + c[4]);
        try {
            XprecFft.unit(1, 0);
        } catch (XprecFftException error) {
            System.out.println("error: " + error.kind() + " " + error.argument());
        }
    }
}
