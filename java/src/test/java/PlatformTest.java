import com.ricemath.xprecfft.Platform;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class PlatformTest {
    private PlatformTest() { }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(final String[] args) {
        Support.check("linux".equals(Platform.system("Linux")), "linux");
        Support.check("macos".equals(Platform.system("Mac OS X")), "macos");
        Support.check("windows".equals(Platform.system("Windows 11")), "windows");
        Support.check("x86_64".equals(Platform.architecture("amd64")), "amd64");
        Support.check("aarch64".equals(Platform.architecture("arm64")), "arm64");
        Support.check("/native/linux-x86_64/libx.so".equals(
            Platform.resource("linux", "x86_64", "libx.so")), "path");
        Support.check(Platform.resource("freebsd", "x86_64", "libx.so") == null, "unknown os");
        Support.check(Platform.resource("linux", "riscv64", "libx.so") == null, "unknown arch");
        final String text = Platform.unsupported("freebsd", "riscv64");
        Support.check(text.contains("freebsd-riscv64"), "names the platform");
        Support.check(text.contains("ricemath.xprec-fft.lib"), "names the property");
        System.out.println("PlatformTest PASS");
    }
}
