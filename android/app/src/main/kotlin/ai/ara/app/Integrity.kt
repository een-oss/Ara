package ai.ara.app

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import java.security.MessageDigest

/**
 * App-signature integrity (docs/ADDON_STORE_DESIGN.md §٨): the official
 * release build is stamped with the SHA-256 of the owner's release signing
 * certificate via the manifest placeholder [MANIFEST_KEY]. A repackaged
 * app is signed with a different key, so the comparison fails.
 *
 * Enforcement scope is deliberately narrow: a failed check only disables
 * PAID add-on activation/installation (the store consults [paidAddonsAllowed])
 * — the free app keeps working, because a false positive must never lock a
 * legitimate user out of their own assistant.
 *
 * In debug builds the placeholder is empty (no release keystore exists
 * yet) and the check is inert by design.
 */
object Integrity {
    private const val MANIFEST_KEY = "ara.expectedCertSha256"

    private fun expected(ctx: Context): String {
        val ai = ctx.packageManager.getApplicationInfo(
            ctx.packageName, PackageManager.GET_META_DATA,
        )
        return ai.metaData?.getString(MANIFEST_KEY)?.trim()?.lowercase().orEmpty()
    }

    private fun actual(ctx: Context): String {
        val sigs = if (Build.VERSION.SDK_INT >= 28) {
            ctx.packageManager
                .getPackageInfo(ctx.packageName, PackageManager.GET_SIGNING_CERTIFICATES)
                .signingInfo?.apkContentsSigners
        } else {
            @Suppress("DEPRECATION")
            ctx.packageManager
                .getPackageInfo(ctx.packageName, PackageManager.GET_SIGNATURES)
                .signatures
        } ?: return ""
        val md = MessageDigest.getInstance("SHA-256")
        return sigs.joinToString(",") { sig ->
            md.digest(sig.toByteArray()).joinToString("") { "%02x".format(it) }
        }
    }

    /** True when paid add-ons may be activated/installed. */
    fun paidAddonsAllowed(ctx: Context, debuggerAttached: Boolean): Boolean {
        if (debuggerAttached) return false
        val exp = expected(ctx)
        if (exp.isEmpty()) return true // no release key stamped yet (debug/dev)
        return actual(ctx).split(",").any { it == exp }
    }
}
