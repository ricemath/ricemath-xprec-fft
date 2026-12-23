import com.ricemath.xprecfft.XprecFft;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has no Java method and no reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() { }

    static String camel(final String name) {
        final StringBuilder out = new StringBuilder();
        boolean up = false;
        for (final char c : name.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(final String[] args) throws Exception {
        final String header = Files.readString(Support.root().resolve(
            "capi/include/ricemath_xprec_fft.h"));
        final String page = Files.readString(Support.root().resolve("java/README.md"));
        final Set<String> methods = new HashSet<>();
        for (final Method m : XprecFft.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        final Matcher found = Pattern.compile("int32_t rm_xprecfft_(\\w+)\\(").matcher(header);
        int checked = 0;
        while (found.find()) {
            final String c = found.group(1);
            // The Java names of "new" and "from" differ, because both are Java keywords or unclear.
            final String java = c.equals("new") ? "create" : c.equals("from") ? "fromDouble" : camel(c);
            final boolean excepted = page.contains("`" + c + "` has no Java method:");
            Support.check(methods.contains(java) || excepted, "no Java method for " + c);
            checked++;
        }
        Support.check(checked == 28, "functions in the header: " + checked);
        System.out.println("CoverageTest PASS (" + checked + " functions)");
    }
}
