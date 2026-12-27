import com.ricemath.gum.kotlin.ErrorKind
import com.ricemath.gum.kotlin.Gum
import com.ricemath.gum.kotlin.GumException
import java.io.File
import kotlin.math.abs
import kotlin.math.pow

/** The tests of the Kotlin package. Run from the repository root with one test name. */

private fun check(ok: Boolean, text: () -> String) {
    if (!ok) throw AssertionError(text())
}

private fun lowerCamel(core: String): String {
    val parts = core.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun coverage() {
    val header = File("capi/include/ricemath_gum.h").readText()
    val names = Regex("(?m)^(?:int32_t|const char \\*) ?(rm_gum_\\w+)\\(")
        .findAll(header).map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty()) { "no function found in the C headers" }
    val wrapper = File("kotlin/src/main/kotlin/com/ricemath/gum/kotlin/Gum.kt").readText()
    val skipped = File("kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .map { it.substringBefore('\t') }.toSet()
    val missing = names.filter { name ->
        val core = name.removePrefix("rm_gum_")
        val f32 = core.endsWith("_f32")
        val base = lowerCamel(if (f32) core.removeSuffix("_f32") else core)
        val method = if (f32) "$base(" else "$base("
        val found = wrapper.contains("JavaGum.$method") || wrapper.contains("JavaGum.${base}F32(")
        !found && name !in skipped
    }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv: $missing" }
    println("coverage ok: ${names.size - skipped.size} functions called, ${skipped.size} listed")
}

private fun num(s: String): Double = when (s.lowercase()) {
    "nan" -> Double.NaN
    "inf", "+inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun numbers(s: String): DoubleArray =
    if (s == "-" || s.isEmpty()) doubleArrayOf() else s.split(",").map(::num).toDoubleArray()

private fun floats(a: DoubleArray, from: Int, to: Int): FloatArray =
    FloatArray(to - from) { a[from + it].toFloat() }

private fun part(a: DoubleArray, from: Int, to: Int): DoubleArray =
    a.copyOfRange(from, minOf(to, a.size))

private typealias Call = (variant: String, n: Int, a: DoubleArray, single: Boolean) -> Double

private fun calls(): Map<String, Call> {
    val m = HashMap<String, Call>()
    m["normal_cdf"] = { _, _, a, s -> if (s) Gum.normalCdf(a[0].toFloat()).toDouble() else Gum.normalCdf(a[0]) }
    m["normal_quantile"] = { _, _, a, s ->
        if (s) Gum.normalQuantile(a[0].toFloat()).toDouble() else Gum.normalQuantile(a[0])
    }
    m["student_t_cdf"] = { _, _, a, s ->
        if (s) Gum.studentTCdf(a[0].toFloat(), a[1].toFloat()).toDouble() else Gum.studentTCdf(a[0], a[1])
    }
    m["student_t_quantile"] = { _, _, a, s ->
        if (s) Gum.studentTQuantile(a[0].toFloat(), a[1].toFloat()).toDouble() else Gum.studentTQuantile(a[0], a[1])
    }
    m["coverage_factor"] = { _, _, a, s ->
        if (s) Gum.coverageFactor(a[0].toFloat(), a[1].toFloat()).toDouble() else Gum.coverageFactor(a[0], a[1])
    }
    m["coverage_probability"] = { _, _, a, s ->
        if (s) {
            Gum.coverageProbability(a[0].toFloat(), a[1].toFloat()).toDouble()
        } else {
            Gum.coverageProbability(a[0], a[1])
        }
    }
    m["expanded_uncertainty"] = { _, _, a, s ->
        if (s) {
            Gum.expandedUncertainty(a[0].toFloat(), a[1].toFloat(), a[2].toFloat()).toDouble()
        } else {
            Gum.expandedUncertainty(a[0], a[1], a[2])
        }
    }
    m["type_b_degrees_of_freedom"] = { _, _, a, s ->
        if (s) Gum.typeBDegreesOfFreedom(a[0].toFloat()).toDouble() else Gum.typeBDegreesOfFreedom(a[0])
    }
    m["uniform_open"] = { v, _, _, s ->
        val bits = java.lang.Long.parseUnsignedLong(v.substring(1))
        if (s) Gum.uniformOpenF32(bits).toDouble() else Gum.uniformOpen(bits)
    }
    m["combined_standard_uncertainty"] = { _, n, a, s ->
        if (s) {
            Gum.combinedStandardUncertainty(floats(a, 0, n), floats(a, n, a.size)).toDouble()
        } else {
            Gum.combinedStandardUncertainty(part(a, 0, n), part(a, n, a.size))
        }
    }
    m["combined_standard_uncertainty_covariance"] = { _, n, a, s ->
        if (s) {
            Gum.combinedStandardUncertaintyCovariance(floats(a, 0, n), floats(a, n, a.size)).toDouble()
        } else {
            Gum.combinedStandardUncertaintyCovariance(part(a, 0, n), part(a, n, a.size))
        }
    }
    m["combined_standard_uncertainty_correlated"] = { _, n, a, s ->
        val e = minOf(2 * n, a.size)
        if (s) {
            Gum.combinedStandardUncertaintyCorrelated(floats(a, 0, n), floats(a, n, e), floats(a, e, a.size))
                .toDouble()
        } else {
            Gum.combinedStandardUncertaintyCorrelated(part(a, 0, n), part(a, n, e), part(a, e, a.size))
        }
    }
    m["effective_degrees_of_freedom"] = { _, n, a, s ->
        val e = minOf(2 * n, a.size)
        if (s) {
            Gum.effectiveDegreesOfFreedom(floats(a, 0, n), floats(a, n, e), floats(a, e, a.size)).toDouble()
        } else {
            Gum.effectiveDegreesOfFreedom(part(a, 0, n), part(a, n, e), part(a, e, a.size))
        }
    }
    return m
}

private fun errorOf(want: String, e: GumException): String? {
    if (want.startsWith("InvalidInput:")) {
        val field = want.removePrefix("InvalidInput:")
        return if (e.kind() != ErrorKind.INVALID_INPUT || e.field() != field) {
            "expected $want, got ${e.kind()} ${e.field()}"
        } else {
            null
        }
    }
    val kind = if (want == "NoValue") ErrorKind.NO_VALUE else ErrorKind.NO_CONVERGENCE
    return if (e.kind() == kind) null else "expected $want, got ${e.kind()}"
}

private fun replayFile(file: File, single: Boolean, calls: Map<String, Call>, failures: MutableList<String>): Int {
    val eps = 2.0.pow(if (single) -23 else -52)
    val col = HashMap<String, Int>()
    val perFunction = HashMap<String, Int>()
    var rows = 0
    for (line in file.readLines()) {
        if (line.startsWith("#") || line.isEmpty()) continue
        val f = line.split("\t")
        if (col.isEmpty()) {
            f.forEachIndexed { i, name -> col[name] = i }
            continue
        }
        fun at(name: String): String = f[col.getValue(name)]
        val call = calls[at("function")] ?: continue
        rows++
        perFunction.merge(at("function"), 1, Int::plus)
        val id = "${file.name} ${f[0]} ${f[1]} args=${at("args")}"
        val want = at("error")
        var y = Double.NaN
        var error: String? = null
        try {
            y = call(at("variant"), if (at("n") == "-") 0 else at("n").toInt(), numbers(at("args")), single)
        } catch (e: GumException) {
            error = if (want == "-") "unexpected ${e.message}" else errorOf(want, e)
            if (error == null) continue
        }
        if (error == null && want != "-") error = "expected $want, got $y"
        if (error != null) {
            failures.add("$id: $error")
            continue
        }
        val o = num(at("o"))
        if (o.isInfinite()) {
            if (y != o) failures.add("$id: infinite oracle $o, got $y")
            continue
        }
        val bound = num(at("k")) * num(at("scale")) * (if (at("unit") == "eps") eps else 1.0)
        val exact = bound <= 0 && y.toRawBits() == o.toRawBits()
        if (!exact && !(abs(y - o) <= bound)) failures.add("$id: got $y oracle $o bound $bound")
        val xs = at("x")
        if (xs != "-") {
            val x = num(xs)
            if (!(abs(y - x) <= bound + abs(x - o))) failures.add("$id: route X got $y x $x")
        }
    }
    for (name in calls.keys) {
        if (name !in perFunction) failures.add("${file.name}: no rows of $name")
    }
    return rows
}

private fun replay() {
    val failures = ArrayList<String>()
    val calls = calls()
    val a = replayFile(File("tests/fixtures/values.tsv"), false, calls, failures)
    val b = replayFile(File("tests/fixtures/values_f32.tsv"), true, calls, failures)
    if (failures.isNotEmpty()) {
        failures.take(40).forEach(System.err::println)
        throw AssertionError("${failures.size} rows failed")
    }
    val covered = calls.keys.map(::lowerCamel).toSet() + setOf("uniformOpenF32")
    val without = Gum::class.java.declaredMethods.map { it.name }.toSortedSet()
        .filter { it !in covered && it != "uniformOpenF32" }
    println("replay ok: $a f64 rows, $b f32 rows")
    println("no replay data (the replay data holds numbers and slices only): ${without.joinToString(", ")}")
}

private fun errors() {
    try {
        Gum.combinedStandardUncertainty(c = doubleArrayOf(3.0, 4.0), u = doubleArrayOf(1.0))
        throw AssertionError("a length mismatch was accepted")
    } catch (e: GumException) {
        check(e.kind() == ErrorKind.INVALID_INPUT) { "kind of the length mismatch: ${e.kind()}" }
        check(e.field().isNotEmpty()) { "the exception names no input" }
        check(e.message!!.startsWith("INVALID_INPUT")) { "message: ${e.message}" }
    }
    try {
        Gum.combinedStandardUncertainty(c = floatArrayOf(3.0f, 4.0f), u = floatArrayOf(1.0f))
        throw AssertionError("a Float length mismatch was accepted")
    } catch (e: GumException) {
        check(e.kind() == ErrorKind.INVALID_INPUT) { "kind of the Float length mismatch: ${e.kind()}" }
    }
    try {
        Gum.combinedStandardUncertainty(c = doubleArrayOf(Double.NaN), u = doubleArrayOf(1.0))
        throw AssertionError("a NaN coefficient was accepted")
    } catch (e: GumException) {
        check(e.kind() == ErrorKind.INVALID_INPUT) { "kind of the NaN input: ${e.kind()}" }
    }
    val u = Gum.combinedStandardUncertainty(c = doubleArrayOf(3.0, 4.0), u = doubleArrayOf(1.0, 1.0))
    check(abs(u - 5.0) <= 1e-12) { "combined standard uncertainty $u" }
    val names = listOf("ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error")
    for ((kind, name) in names.withIndex()) {
        for (position in intArrayOf(0, 1, 255)) {
            val code = (position shl 8) or kind
            check(Gum.errorKind(code) == kind) { "C kind of $code" }
            check(Gum.errorKindName(code) == name) { "C name of $code" }
        }
    }
    println("errors ok")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->")) { "the page says: in preparation" }
    check(text.contains("## Release notes")) { "no release notes" }
    val begin = text.indexOf("<!-- kotlin-functions:begin -->")
    val end = text.indexOf("<!-- kotlin-functions:end -->")
    check(begin in 0 until end) { "the function table markers are missing" }
    val table = text.substring(begin, end)
    val wrapper = File("kotlin/src/main/kotlin/com/ricemath/gum/kotlin/Gum.kt").readText()
    val names = Regex("(?m)^    fun (\\w+)\\(").findAll(wrapper).map { it.groupValues[1] }.toSortedSet()
    val missing = names.filter { !table.contains("| `$it` |") }
    check(missing.isEmpty()) { "functions with no line in the table of the page: $missing" }
    println("page ok: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
