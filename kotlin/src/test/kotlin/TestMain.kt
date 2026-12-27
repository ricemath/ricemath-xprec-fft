import com.ricemath.xprecfft.XprecFftException
import com.ricemath.xprecfft.kotlin.ComplexDouble
import com.ricemath.xprecfft.kotlin.DoubleDouble
import com.ricemath.xprecfft.kotlin.Variance
import com.ricemath.xprecfft.kotlin.XprecFft
import java.math.BigDecimal
import java.math.BigInteger
import java.nio.file.Files
import java.nio.file.Path
import java.util.concurrent.Callable
import java.util.concurrent.Executors
import kotlin.system.exitProcess

private fun root(): Path = Path.of(System.getProperty("xprecfft.root", ".")).toAbsolutePath()

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun bits(vararg v: Double): String = v.joinToString(",") { "%016x".format(it.toRawBits()) }

private fun nums(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

private fun sample(i: Int, k: Int): Double = ((i * 37 + k * 11 + 5) % 17) / 8.0 - 1.0

private fun sd(i: Int): Double = ((i * 5 + 3) % 7) / 16.0

private fun complexSamples(n: Int): DoubleArray {
    val x = DoubleArray(4 * n)
    for (i in 0 until n) {
        x[4 * i] = sample(i, 0)
        x[4 * i + 2] = sample(i, 1)
    }
    return x
}

private fun realSamples(n: Int, k: Int): DoubleArray {
    val x = DoubleArray(2 * n)
    for (i in 0 until n) x[2 * i] = sample(i, k)
    return x
}

private fun reference(): Map<String, String> {
    val file = root().resolve(System.getProperty("xprecfft.reference", "target/kotlin/reference.txt"))
    return Files.readAllLines(file).associate {
        val p = it.split("\t")
        "${p[0]}#${p[1]}" to p[2]
    }
}

private fun floats(hex: String): DoubleArray =
    hex.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private fun fixtures(): List<List<String>> {
    val lines = Files.readAllLines(root().resolve("tests/fixtures/values.tsv"))
    return lines.drop(2).map { it.split("\t") }
}

private fun camel(name: String): String {
    val out = StringBuilder()
    var up = false
    for (c in name) {
        if (c == '_') up = true else { out.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return out.toString()
}

private fun kotlinName(c: String): String = when (c) { "new" -> "create"; "from" -> "fromDouble"; else -> camel(c) }

private fun headerFunctions(): List<String> {
    val header = Files.readString(root().resolve("capi/include/ricemath_xprec_fft.h"))
    return Regex("int32_t rm_xprecfft_(\\w+)\\(").findAll(header).map { it.groupValues[1] }.toList()
}

private fun exceptions(): Map<String, String> {
    val file = root().resolve("kotlin/not-in-this-package.tsv")
    return Files.readAllLines(file).filter { it.isNotBlank() }.associate {
        val p = it.split("\t", limit = 2)
        check(p.size == 2 && p[1].isNotBlank(), "line without a reason: $it")
        p[0] to p[1]
    }
}

private fun coverage() {
    val names = headerFunctions()
    check(names.isNotEmpty(), "no function found in the C headers")
    val methods = XprecFft::class.java.declaredMethods.filter { java.lang.reflect.Modifier.isPublic(it.modifiers) }
        .map { it.name }.toSet()
    val excepted = exceptions()
    for (c in names) {
        check(kotlinName(c) in methods || c in excepted, "no Kotlin call and no line in not-in-this-package.tsv for $c")
    }
    println("coverage PASS (${names.size} functions, ${excepted.size} left out)")
}

private fun near(value: DoubleDouble, hi: Double, lo: Double, scale: String, label: String) {
    val gap = BigDecimal(value.hi).add(BigDecimal(value.lo)).subtract(BigDecimal(hi).add(BigDecimal(lo))).abs()
    val limit = BigDecimal(scale.toDouble()).divide(BigDecimal(BigInteger.ONE.shiftLeft(100)))
    check(gap <= limit, "fixture $label")
}

private fun replay() {
    val ref = reference()
    val seen = HashSet<String>()
    val counter = HashMap<String, Int>()
    var total = 0
    for (row in fixtures()) {
        val name = row[0]
        val a = row[1].split(";")
        val got: DoubleArray = when (name) {
            "dft" -> XprecFft.fft(nums(a[1]), a[0].toInt())
            "rfft" -> XprecFft.rfft(nums(a[0]))
            "convolve" -> XprecFft.convolve(nums(a[0]), nums(a[1]))
            "czt" -> XprecFft.czt(nums(a[3]), a[0].toDouble(), a[1].toDouble(), a[2].toInt())
            "deconvolve" -> {
                val d = XprecFft.deconvolve(nums(a[0]), nums(a[1]))
                d.values + doubleArrayOf(d.factor)
            }
            else -> continue
        }
        val index = counter.merge(name, 1, Int::plus)!! - 1
        check(bits(*got) == ref["$name#$index"], "fixture $name $index")
        seen.add(name)
        total++
    }
    check(total >= 40, "transform fixtures replayed: $total")
    var scalars = 0
    for (row in fixtures()) {
        val name = row[0]
        if (name == "unit") {
            val kn = row[1].split(";")
            val u = XprecFft.unit(kn[0].toLong(), kn[1].toLong())
            val want = nums(row[3])
            near(u.re, want[0], want[1], row[4], row[1])
            near(u.im, want[2], want[3], row[4], row[1])
            scalars++
            continue
        }
        if (name !in setOf("add", "sub", "mul", "div", "sqrt")) continue
        val p = nums(row[1])
        val x = DoubleDouble(p[0], p[1])
        val y = if (name == "sqrt") x else DoubleDouble(p[2], p[3])
        val value = when (name) {
            "add" -> XprecFft.add(x, y)
            "sub" -> XprecFft.sub(x, y)
            "mul" -> XprecFft.mul(x, y)
            "div" -> XprecFft.div(x, y)
            else -> XprecFft.sqrt(x)
        }
        val want = nums(row[3])
        near(value, want[0], want[1], row[4], row[1])
        seen.add(name)
        scalars++
    }
    check(scalars >= 470, "scalar fixtures checked: $scalars")
    seen.add("unit")
    uncertainty(ref, seen)
    // The Java package has no float form, so there is no float data to replay.
    for (c in headerFunctions()) {
        val k = c.removeSuffix("_u")
        val covered = c in seen || k in seen || c in setOf("fft", "new", "from", "hi", "lo", "is_finite", "neg", "irfft") ||
            c.endsWith("_u") && c.removeSuffix("_u") in seen
        if (!covered) println("no replay data: $c (the fixtures hold no case for this function)")
    }
    println("replay PASS ($total transform fixtures, $scalars scalar fixtures)")
}

private fun uncertainty(ref: Map<String, String>, seen: MutableSet<String>) {
    for ((n, one) in listOf(Pair(6, false), Pair(5, false), Pair(4, true))) {
        val x = complexSamples(n)
        val std = if (one) doubleArrayOf(0.125, 0.25) else DoubleArray(2 * n).also {
            for (i in 0 until n) { it[2 * i] = sd(i); it[2 * i + 1] = sd(i + 3) }
        }
        for (d in 0..1) {
            val direction = if (d == 0) -1 else 1
            val u = XprecFft.fftU(x, std, direction = direction)
            check(bits(*(u.values + u.variances)) == ref["fft_u#${n * 10 + d}"], "fft_u $n $d")
            check(bits(*u.values) == bits(*XprecFft.fft(x, direction)), "fft_u values")
        }
        val stdReal = if (one) doubleArrayOf(0.125) else DoubleArray(n) { sd(it) }
        val r = XprecFft.rfftU(realSamples(n, 2), stdReal)
        check(bits(*(r.values + r.variances)) == ref["rfft_u#$n"], "rfft_u $n")
        val z = XprecFft.cztU(x, 0.125, 0.0625, 7, std)
        check(bits(*(z.values + z.variances)) == ref["czt_u#$n"], "czt_u $n")
        val zero = XprecFft.fftU(x, doubleArrayOf(0.0, 0.0))
        check(zero.variances.all { it == 0.0 }, "zero uncertainty gives zero variance")
    }
    val cv = XprecFft.convolveU(realSamples(5, 3), realSamples(3, 4), DoubleArray(5) { sd(it) }, doubleArrayOf(0.0625))
    val cw = floats(ref["convolve_u#0"]!!)
    check(bits(*cv.values) == bits(*cw.copyOfRange(0, 14)), "convolve_u values")
    check(bits(*cv.variances) == bits(*cw.copyOfRange(14, cw.size)), "convolve_u variances")
    val h = doubleArrayOf(4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)
    val dc = XprecFft.deconvolveU(realSamples(6, 5), h, DoubleArray(6) { sd(it) })
    val dw = floats(ref["deconvolve_u#0"]!!)
    check(bits(*dc.values) == bits(*dw.copyOfRange(0, 12)), "deconvolve_u values")
    check(bits(*dc.variances) == bits(*dw.copyOfRange(12, 18)), "deconvolve_u variances")
    check(bits(dc.factor) == bits(*dw.copyOfRange(18, dw.size)), "deconvolve_u factor")
    seen.addAll(listOf("fft_u", "rfft_u", "czt_u", "convolve_u", "deconvolve_u", "irfft"))
}

private fun expect(kind: XprecFftException.Kind, name: String, call: () -> Unit) {
    try {
        call()
    } catch (error: XprecFftException) {
        check(error.kind() == kind, "kind ${error.kind()} for $name")
        check(error.argument() == name, "name ${error.argument()}")
        check(error.reason().isNotEmpty(), "reason")
        return
    }
    throw AssertionError("no error for $name")
}

private fun errors() {
    val invalid = XprecFftException.Kind.INVALID_INPUT
    expect(invalid, "n") { XprecFft.unit(1, 0) }
    expect(invalid, "self") { XprecFft.sqrt(DoubleDouble(-1.0)) }
    expect(invalid, "x") { XprecFft.fft(DoubleArray(0)) }
    expect(invalid, "direction") { XprecFft.fft(DoubleArray(8).also { it[0] = 1.0 }, direction = 0) }
    expect(XprecFftException.Kind.LENGTH, "x") { XprecFft.fft(doubleArrayOf(1.0, 0.0, 0.0)) }
    expect(invalid, "x") { XprecFft.fft(doubleArrayOf(Double.NaN, 0.0, 0.0, 0.0)) }
    expect(invalid, "std_dev") { XprecFft.fftU(doubleArrayOf(1.0, 0.0, 0.0, 0.0), doubleArrayOf(-1.0, 0.0)) }
    expect(invalid, "std_dev_a") {
        XprecFft.convolveU(doubleArrayOf(1.0, 0.0), doubleArrayOf(1.0, 0.0), doubleArrayOf(-1.0), doubleArrayOf(0.0))
    }
    expect(XprecFftException.Kind.OVERFLOW, "k") { XprecFft.unit(-1, 4) }
    expect(invalid, "value") {
        XprecFft.amplitudePhaseUncertainty(ComplexDouble(DoubleDouble(0.0), DoubleDouble(0.0)), Variance(1.0, 1.0))
    }
    check(Math.abs(XprecFft.unit(1, 4).im.hi - 1.0) < 1e-30, "unit(1, 4) = i")
    check(XprecFft.fftScratchLen(8) > 0, "scratch length")
    check(XprecFft.isFinite(XprecFft.create(1.0, 1e-20)), "is_finite")
    check(XprecFft.hi(XprecFft.fromDouble(2.5)) == 2.5, "hi")
    check(XprecFft.lo(XprecFft.neg(XprecFft.create(1.0, 1e-20))) == -1e-20, "lo")
    val polar = XprecFft.amplitudePhaseUncertainty(
        ComplexDouble(DoubleDouble(3.0), DoubleDouble(4.0)), Variance(re = 0.01, im = 0.01))
    check(Math.abs(polar.amplitude - 0.1) < 1e-12, "amplitude uncertainty")
    check(Math.abs(polar.phase - 0.02) < 1e-12, "phase uncertainty")
    val x = complexSamples(12)
    val want = bits(*XprecFft.fft(x))
    val pool = Executors.newFixedThreadPool(4)
    try {
        val jobs = (0 until 4).map { pool.submit(Callable { (0 until 200).all { bits(*XprecFft.fft(x)) == want } }) }
        for (j in jobs) check(j.get(), "thread result differs")
    } finally {
        pool.shutdown()
    }
    println("errors PASS")
}

/** Checks the page, and compares the output of its example with the file named by the second argument. */
private fun page(actual: String?) {
    val text = Files.readString(root().resolve("kotlin/README.md"))
    check("<!-- package: in preparation -->" !in text, "the page says: in preparation")
    val exampleOut = Regex("(?s)\nOutput:\n\n```text\n(.*?)```").find(text)
    check(exampleOut != null, "the page has no Output block")
    check(Regex("(?s)```kotlin\n.*?```").containsMatchIn(text), "the page has no example")
    val methods = XprecFft::class.java.declaredMethods.map { it.name }.toSet()
    val excepted = exceptions()
    for (c in headerFunctions()) {
        val name = kotlinName(c)
        check("`$name`" in text || ("`$c`" in text && c in excepted), "the page has no line for $c")
        check(name in methods || c in excepted, "no call for $c")
    }
    if (actual != null) {
        val got = Files.readString(Path.of(actual))
        check(got == exampleOut!!.groupValues[1], "the output of the example differs from the page:\n$got")
    }
    println("page PASS")
}

fun main(args: Array<String>) {
    try {
        when (args.firstOrNull()) {
            "coverage" -> coverage()
            "replay" -> replay()
            "errors" -> errors()
            "page" -> page(args.getOrNull(1))
            else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
        }
    } catch (e: Throwable) {
        e.printStackTrace()
        exitProcess(1)
    }
}
