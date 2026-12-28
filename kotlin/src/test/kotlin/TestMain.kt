// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx.kotlin

import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method

// Tests of the Kotlin package. Run one test: coverage, replay, errors or page.
// Each test fails with an exception. The paths come from system properties set by kotlin/gate.sh.

private val NAMES = listOf(
    "crossflow_cmax_mixed_effectiveness", "crossflow_cmin_mixed_effectiveness",
    "crossflow_both_mixed_effectiveness", "crossflow_cmax_mixed_ntu", "crossflow_cmin_mixed_ntu",
    "crossflow_both_mixed_peak", "crossflow_both_mixed_ntu", "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_effectiveness_approx", "crossflow_unmixed_ntu", "counterflow_ntu",
    "parallel_flow_ntu", "phase_change_ntu", "shell_tube_correction_factor", "shell_tube_max_p",
    "correction_factor", "log_mean_temperature_difference", "counterflow_lmtd",
    "parallel_flow_lmtd", "p_and_r", "mean_temperature_difference", "ua_from_temperatures",
    "shell_tube_effectiveness", "shell_tube_ntu", "series_counterflow_effectiveness",
    "series_counterflow_unit_effectiveness", "series_parallel_effectiveness",
    "series_parallel_unit_effectiveness", "counterflow_effectiveness",
    "parallel_flow_effectiveness", "phase_change_effectiveness", "counterflow_temperatures_at",
    "parallel_flow_temperatures_at", "effectiveness", "rate", "ntu", "size_ua",
)

private fun property(name: String): String =
    System.getProperty(name) ?: throw IllegalStateException("the system property $name is not set")

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun hxMethods(): List<Method> =
    Hx::class.java.declaredMethods.filter { !it.isSynthetic && it.declaringClass == Hx::class.java }

/** Returns d, f or m: the double, single or measured form of a wrapper method. */
private fun kindOf(method: Method): Char = when {
    method.parameterTypes.any { it == Measured::class.java } -> 'm'
    method.parameterTypes.any { it == Float::class.javaPrimitiveType } -> 'f'
    else -> 'd'
}

private fun headerNames(): List<String> {
    val pattern = Regex("^[A-Za-z0-9_ ]+?[ *](rm_\\w+)\\(", RegexOption.MULTILINE)
    return property("hx.headers").split(",").flatMap { path ->
        pattern.findAll(File(path).readText()).map { it.groupValues[1] }.toList()
    }
}

/** Returns the base name and the form (d, f, m, or x for no form) of a C function name. */
private fun classify(name: String): Pair<String, Char> {
    val rules = listOf(
        "rm_ht_hx_(.+)_f32_u" to 'x', "rm_ht_hx_(.+)_u" to 'x',
        "rm_hx_(.+)_propagate_f32" to 'x', "rm_hx_(.+)_propagate" to 'm',
        "rm_hx_(.+)_f32" to 'f', "rm_hx_(.+)" to 'd',
    )
    for ((pattern, form) in rules) {
        val match = Regex(pattern).matchEntire(name)
        if (match != null) return match.groupValues[1] to form
    }
    return name to 'x'
}

private fun coverage() {
    val names = headerNames()
    if (names.isEmpty()) throw AssertionError("the header scan found no function")
    val have = hxMethods().map { it.name.lowercase() to kindOf(it) }.toSet()
    val reasons = File(property("hx.tsv")).readLines().filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        if (cells.size != 2 || cells[1].isBlank()) throw AssertionError("bad line in the tsv: $it")
        cells[0] to cells[1]
    }
    val stale = reasons.keys.filter { it !in names }
    if (stale.isNotEmpty()) throw AssertionError("the tsv names a function not in the headers: $stale")
    val missing = mutableListOf<String>()
    var called = 0
    for (name in names) {
        val (base, form) = classify(name)
        val key = if (name == "rm_hx_version") "version" to 'd' else camel(base).lowercase() to form
        if (key in have) {
            called++
        } else if (name !in reasons) {
            missing.add(name)
        }
    }
    if (missing.isNotEmpty()) {
        throw AssertionError("no Kotlin call and no line in not-in-this-package.tsv: $missing")
    }
    println("coverage: ${names.size} C functions, $called with a Kotlin call, ${reasons.size} with a reason")
}

private fun bits(value: Double): String = "%016x".format(java.lang.Double.doubleToRawLongBits(value))

private fun render(result: Any): String = when (result) {
    is Double -> bits(result)
    is Float -> bits(result.toDouble())
    else -> result.javaClass.methods
        .filter { it.name.startsWith("component") }
        .sortedBy { it.name.removePrefix("component").toInt() }
        .joinToString(",") { render(it.invoke(result)) }
}

private fun find(name: String, count: Int, single: Boolean): Method =
    hxMethods().firstOrNull {
        it.name == name && it.parameterCount == count && kindOf(it) != 'm' && (kindOf(it) == 'f') == single
    } ?: throw IllegalStateException("no Kotlin function $name with $count arguments")

private fun replayRow(row: List<String>): List<String> {
    val single = row[1] == "f32"
    val given = if (row[4] == "-") emptyList() else row[4].split(",")
    val method = find(camel(NAMES[row[2].toInt()]), given.size, single)
    val args: List<Any> = given.mapIndexed { i, text ->
        val value = java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(text, 16))
        when (method.parameterTypes[i]) {
            Arrangement::class.java -> Arrangement.fromCode(value.toInt())
            Int::class.javaPrimitiveType -> value.toInt()
            Float::class.javaPrimitiveType -> value.toFloat()
            else -> value
        }
    }
    return try {
        listOf("0", "-", render(method.invoke(Hx, *args.toTypedArray<Any>())))
    } catch (wrapped: InvocationTargetException) {
        val error = wrapped.cause as? HtHxException ?: throw wrapped
        // The library status codes 1 to 6 are the first six kinds, in order.
        val status = (error.kind().ordinal + 1) + 256 * (error.inputPosition() + 1)
        listOf(status.toString(), error.field().ifEmpty { "-" }, "-")
    }
}

private fun replay() {
    var rows = 0
    var end = -1
    var differences = 0
    val seen = HashSet<String>()
    for (line in File(property("hx.results")).readLines()) {
        if (line.startsWith("END ")) {
            end = line.substring(4).toInt()
            continue
        }
        val row = line.split("\t")
        rows++
        if (row[2].toInt() >= NAMES.size) continue // the F factor functions have their own checks
        seen.add(row[1] + ":" + row[2])
        val got = replayRow(row)
        if (got[0] != row[6] || got[1] != row[7] || got[2] != row[5]) {
            differences++
            if (differences <= 10) println("difference at ${row[3]} ${NAMES[row[2].toInt()]}: got $got")
        }
    }
    if (differences != 0) throw AssertionError("$differences of $rows rows differ")
    if (rows != end) throw AssertionError("row count $rows differs from END $end")
    if (seen.size != 2 * NAMES.size) throw AssertionError("a function has no row in both precisions")
    val replayed = NAMES.map { camel(it) }.toSet()
    for (name in hxMethods().map { it.name }.toSortedSet()) {
        if (name !in replayed) println("no replay data for $name: the results file has no rows for it")
    }
    println("replay: $rows rows agree")
}

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private inline fun <reified T : Throwable> raises(block: () -> Unit): T {
    try {
        block()
    } catch (error: Throwable) {
        if (error is T) return error
        throw error
    }
    throw AssertionError("no ${T::class.simpleName} was thrown")
}

private fun errors() {
    val error = raises<HtHxException> { Hx.counterflowEffectiveness(-1.0, 1.0) }
    check(error.kind() == ErrorKind.INVALID_INPUT, "kind ${error.kind()}")
    check(error.field() == "ntu" && error.inputPosition() == 0, "field ${error.field()}")
    check(error.message!!.startsWith("INVALID_INPUT in input ntu"), "message ${error.message}")
    raises<HtHxException> { Hx.counterflowEffectiveness(-1.0f, 1.0f) }
    raises<HtHxException> { Hx.counterflowEffectiveness(Measured(1.0, -1.0), Measured(1.0)) }
    val rating = Hx.rate(Arrangement.COUNTERFLOW, tHotIn = 400.0, tColdIn = 300.0, cHot = 10.0, cCold = 20.0, ua = 15.0)
    check(Math.abs(rating.duty - 690.785) < 0.001, "duty ${rating.duty}")
    val plain = Hx.shellTubeEffectiveness(ntu = 1.0, cr = 0.5)
    check(plain == Hx.shellTubeEffectiveness(ntu = 1.0, cr = 0.5, shellPasses = 1), "default passes")
    val measured = Hx.counterflowEffectiveness(Measured(1.0, 0.1), Measured(1.0))
    check(measured.value() == Hx.counterflowEffectiveness(1.0, 1.0), "the value of a Measured call")
    check(measured.stdDev() > 0.0, "the standard deviation of a Measured call")
    check(Hx.version().isNotEmpty(), "version")
    println("errors: ok")
}

private fun page() {
    val text = File(property("hx.readme")).readText()
    check("<!-- package: in preparation -->" !in text, "the page still says in preparation")
    for (heading in listOf("## Install", "## Example", "## How to read an error", "## Release notes")) {
        check(text.lines().contains(heading), "the page has no $heading")
    }
    val names = hxMethods().map { it.name }.toSortedSet()
    for (name in names) check("`Hx.$name`" in text, "the table of the page has no line for $name")
    for (line in File(property("hx.tsv")).readLines().filter { it.isNotBlank() }) {
        val name = line.substringBefore("\t")
        check("`$name`" in text, "the page does not name $name")
    }
    println("page: ${names.size} functions in the table")
}

fun main(arguments: Array<String>) {
    when (arguments.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("name one test: coverage, replay, errors or page")
    }
}
