package ai.ara.app

import android.util.Log
import org.json.JSONObject

/**
 * Store spec A1: defensive manifest parsing. The remote catalog is
 * untrusted input: it is parsed on the IO dispatcher into typed values
 * with defaults, invalid entries are skipped and logged, and nothing in
 * composition ever calls getString/getInt on raw remote JSON.
 */
data class Addon(
    val id: String,
    val kind: String,
    val nameAr: String,
    val nameEn: String,
    val descAr: String,
    val descEn: String,
    val icon: String,
    val order: Int,
    val status: String,
    val durationDays: Int?,
    val minRamGb: Double,
    val minFreeMb: Long,
    val priceEgpEg: Long,
    val priceUsdLow: String,
    val priceUsdMid: String,
    val priceUsdHigh: String,
    val free: Boolean = false,
    /** Percent off when renewing; 0 = no discount (manifest field renewal_discount_percent). */
    val renewalDiscountPercent: Int = 0,
) {
    /** Paid add-ons are monthly subscriptions: 30 days unless the manifest says otherwise. */
    val billingDays: Int? get() = if (free) null else (durationDays ?: 30)
    val isMonthly: Boolean get() = billingDays == 30
    val available: Boolean get() = status == "available"
    fun name(arabic: Boolean) = if (arabic) nameAr else nameEn
    fun desc(arabic: Boolean) = if (arabic) descAr else descEn
}

data class AddonCatalog(
    val schemaVersion: Int,
    val minAppVersion: Int,
    val addons: List<Addon>,
    /** Ids (or reasons) of entries skipped as invalid - surfaced in logs. */
    val skipped: Int,
)

/** Add-ons that need no license: their pack ships in the APK or downloads without a code. */
val FREE_ADDON_IDS = setOf("arabic-proofreader", "arabic-voice")

object AddonParser {
    private const val TAG = "AddonParser"
    const val SUPPORTED_SCHEMA_MIN = 1
    const val SUPPORTED_SCHEMA_MAX = 3

    /** The core's fetch path returns the bare addons array (schema fields
     *  stay a manifest-root concern, wired with manifest signing, A2). */
    fun parseAddons(addonsJson: String): AddonCatalog =
        parse("""{"version":1,"addons":$addonsJson}""")

    fun parse(manifestJson: String): AddonCatalog {
        val root = JSONObject(manifestJson)
        val schema = root.optInt("version", 1)
        val minApp = root.optInt("min_app_version", 0)
        val raw = root.optJSONArray("addons")
        val out = ArrayList<Addon>()
        var skipped = 0
        if (raw != null) {
            for (i in 0 until raw.length()) {
                val o = raw.optJSONObject(i)
                val parsed = o?.let { parseOne(it) }
                if (parsed == null) {
                    skipped++
                    Log.w(TAG, "skipping invalid manifest entry at index $i")
                } else {
                    out += parsed
                }
            }
        }
        return AddonCatalog(schema, minApp, out, skipped)
    }

    private fun parseOne(o: JSONObject): Addon? {
        // id and at least one name are the minimum a card can render.
        val id = o.optString("id").takeIf { it.isNotBlank() } ?: return null
        val nameAr = o.optString("name_ar")
        val nameEn = o.optString("name_en")
        if (nameAr.isBlank() && nameEn.isBlank()) return null
        return Addon(
            id = id,
            kind = o.optString("kind", "roles"),
            nameAr = nameAr.ifBlank { nameEn },
            nameEn = nameEn.ifBlank { nameAr },
            descAr = o.optString("desc_ar"),
            descEn = o.optString("desc_en"),
            icon = o.optString("icon"),
            order = o.optInt("order", 99),
            status = o.optString("status", "coming_soon"),
            durationDays = if (o.isNull("duration_days")) null else o.optInt("duration_days").takeIf { it > 0 },
            minRamGb = o.optDouble("min_ram_gb", 3.0),
            minFreeMb = o.optLong("min_free_mb", 0),
            priceEgpEg = o.optLong("price_egp_eg", 0),
            priceUsdLow = o.optString("price_usd_low", ""),
            priceUsdMid = o.optString("price_usd_mid", ""),
            priceUsdHigh = o.optString("price_usd_high", ""),
            // The Arabic proofreader and the voice pack are free. The id list
            // covers a cached or older manifest that lacks the flag.
            free = o.optBoolean("free", false) || id in FREE_ADDON_IDS,
            renewalDiscountPercent = o.optInt("renewal_discount_percent", 0).coerceIn(0, 100),
        )
    }
}

/** A6: add-on icons are a fixed bundled set, mapped in code - never
 *  getIdentifier(), which isShrinkResources strips in release builds. */
fun addonIconRes(icon: String): Int = when (icon) {
    "ic_addon_study" -> R.drawable.ic_addon_study
    "ic_addon_proof" -> R.drawable.ic_addon_proof
    "ic_addon_formal" -> R.drawable.ic_addon_formal
    "ic_addon_personal" -> R.drawable.ic_addon_personal
    "ic_addon_marketing" -> R.drawable.ic_addon_marketing
    "ic_addon_images" -> R.drawable.ic_addon_images
    "ic_addon_voice" -> R.drawable.ic_addon_voice
    "ic_addon_business" -> R.drawable.ic_addon_business
    "ic_addon_law" -> R.drawable.ic_addon_law
    "ic_addon_pro" -> R.drawable.ic_addon_pro
    else -> R.drawable.ic_addon_pro
}
