package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import java.io.File

/**
 * The language picker must not promise a language the app cannot draw, and
 * Arabic - the app's first language - must never fall back to English inside
 * an Arabic screen. Pure file checks over `res/values*`, so they run in CI
 * without a device.
 */
class LocaleCoverageTest {

    /** `src/main/res`, found from the unit test's working directory. */
    private fun resDir(): File? {
        var dir: File? = File("").absoluteFile
        repeat(6) {
            val candidate = File(dir, "src/main/res")
            if (candidate.isDirectory) return candidate
            dir = dir?.parentFile
        }
        return null
    }

    /** Translatable strings of one values folder: name -> text. */
    private fun strings(dir: File): Map<String, String> {
        val file = File(dir, "strings.xml")
        if (!file.isFile) return emptyMap()
        val out = LinkedHashMap<String, String>()
        Regex("<string\\s+name=\"([^\"]+)\"([^>]*)>(.*?)</string>", RegexOption.DOT_MATCHES_ALL)
            .findAll(file.readText())
            .forEach { m ->
                if (!m.groupValues[2].contains("translatable=\"false\"")) {
                    out[m.groupValues[1]] = m.groupValues[3]
                }
            }
        return out
    }

    /** English is the base folder; Android keeps Indonesian under the legacy
     *  `in` qualifier. */
    private fun folderFor(tag: String): String = when (tag) {
        "en" -> "values"
        "id" -> "values-in"
        else -> "values-$tag"
    }

    private fun placeholders(text: String): List<String> =
        Regex("%(?:\\d+\\$)?[sd]").findAll(text).map { it.value }.sorted().toList()

    @Test
    fun arabicTranslatesEveryTranslatableString() {
        val res = resDir()
        assumeTrue("app resources not found from ${File("").absolutePath}", res != null)
        val base = strings(File(res, "values"))
        assertTrue("base strings did not parse (${base.size})", base.size > 400)
        val ar = strings(File(res, "values-ar"))
        val missing = base.keys - ar.keys
        assertEquals("Arabic is missing: ${missing.take(10)}", emptyList<String>(), missing.toList())
    }

    @Test
    fun everyOfferedLanguageHasItsResources() {
        val res = resDir()
        assumeTrue("app resources not found from ${File("").absolutePath}", res != null)
        for (tag in SUPPORTED_LANGUAGE_TAGS.filter { it != "system" }) {
            assertTrue(
                "the picker offers \"$tag\" but res/${folderFor(tag)} does not exist",
                File(res, folderFor(tag)).isDirectory,
            )
        }
    }

    @Test
    fun noLanguageFolderIsUnreachableFromThePicker() {
        val res = resDir()
        assumeTrue("app resources not found from ${File("").absolutePath}", res != null)
        val offered = SUPPORTED_LANGUAGE_TAGS.map { folderFor(it) }.toSet()
        val unreachable = res.listFiles()
            .orEmpty()
            .filter { it.isDirectory && it.name.startsWith("values-") }
            // Dialect overrides (values-ar-rEG) ride on their base language.
            .filterNot { it.name.contains("-r") || it.name.startsWith("values-b+") }
            .map { it.name }
            .filterNot { it in offered }
        assertEquals("translations nobody can select: $unreachable", emptyList<String>(), unreachable)
    }

    @Test
    fun everyTranslationKeepsItsPlaceholders() {
        val res = resDir()
        assumeTrue("app resources not found from ${File("").absolutePath}", res != null)
        val base = strings(File(res, "values"))
        val problems = ArrayList<String>()
        res.listFiles().orEmpty().filter { it.isDirectory && it.name.startsWith("values-") }.forEach { dir ->
            strings(dir).forEach { (key, text) ->
                val expected = base[key] ?: return@forEach
                if (placeholders(expected) != placeholders(text)) {
                    problems.add("${dir.name}/$key: ${placeholders(text)} vs ${placeholders(expected)}")
                }
            }
        }
        assertEquals("format placeholders changed by a translation: $problems", emptyList<String>(), problems)
    }
}
