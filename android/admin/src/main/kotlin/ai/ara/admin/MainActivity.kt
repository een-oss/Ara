package ai.ara.admin

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import uniffi.ara_ffi.adminGenkey
import uniffi.ara_ffi.adminIssue
import uniffi.ara_ffi.adminSealPack

/** The 10 store add-ons (addons/manifest.json). Days come from each pack's
 *  duration_days; 0 = lifetime. */
private val ADDONS = listOf(
    "study-assistant", "arabic-proofreader", "formal-writer", "personal-assistant",
    "marketing-suite", "images-suite", "arabic-voice", "business-assistant",
    "knowledge-law-eg", "pro-model",
)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val vault = KeyVault(this)
        setContent {
            MaterialTheme {
                Surface(Modifier.fillMaxSize()) { AdminScreen(vault) }
            }
        }
    }
}

@Composable
fun AdminScreen(vault: KeyVault) {
    val ctx = LocalContext.current
    var hasKey by remember { mutableStateOf(vault.get("license_key") != null) }
    var publicHex by remember { mutableStateOf(vault.get("license_pub") ?: "") }
    // The private key is shown exactly once, right after generation.
    var backupHex by remember { mutableStateOf<String?>(null) }
    var deviceId by remember { mutableStateOf("") }
    var addon by remember { mutableStateOf(ADDONS.first()) }
    var days by remember { mutableStateOf("0") }
    var code by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf<String?>(null) }

    var addonPickerOpen by remember { mutableStateOf(false) }

    Column(
        Modifier
            .fillMaxSize()
            // Same class of fix as the main app (2026-11-28): never render
            // under the status bar, and never under the keyboard.
            .statusBarsPadding()
            .imePadding()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("ARA Admin — إصدار رموز التفعيل", style = MaterialTheme.typography.headlineSmall)

        if (!hasKey) {
            Text("لا يوجد مفتاح توقيع على هذا الهاتف بعد. ولّده مرة واحدة؛ يُحفظ مشفّرًا هنا ولا يغادر الجهاز إلا بنسختك الاحتياطية اليدوية.")
            error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
            Button(onClick = {
                error = null
                try {
                    val j = JSONObject(adminGenkey())
                    vault.put("license_key", j.getString("private_hex"))
                    vault.put("license_pub", j.getString("public_hex"))
                    publicHex = j.getString("public_hex")
                    backupHex = j.getString("private_hex")
                    hasKey = true
                } catch (e: Exception) {
                    error = e.message
                }
            }) { Text("توليد المفتاح") }
            return@Column
        }

        if (publicHex.isNotEmpty()) {
            Text("المفتاح العام (أرسله للمطوّر ليُزرع في التطبيق):", style = MaterialTheme.typography.titleSmall)
            SelectionContainer { Text(publicHex, style = MaterialTheme.typography.bodySmall) }
        }
        backupHex?.let {
            Text("انسخ مفتاحك الخاص الآن واحفظه في مكان آمن (فلاشة أو ورقة). لن يظهر مجددًا:", color = MaterialTheme.colorScheme.error)
            SelectionContainer { Text(it, style = MaterialTheme.typography.bodySmall) }
            TextButton(onClick = { backupHex = null }) { Text("حفظته، أخفِه") }
        }

        OutlinedTextField(
            value = deviceId,
            onValueChange = { deviceId = it },
            label = { Text("معرّف جهاز العميل") },
            modifier = Modifier.fillMaxWidth(),
        )
        // The add-on picker used to cycle all 10 entries one tap at a
        // time, cramped on one row; now it opens a proper list (user
        // report 2026-11-28: fix the admin settings screen).
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("الإضافة: $addon", Modifier.weight(1f))
            TextButton(onClick = { addonPickerOpen = true }) { Text("تغيير") }
        }
        if (addonPickerOpen) {
            AlertDialog(
                onDismissRequest = { addonPickerOpen = false },
                title = { Text("اختر الإضافة") },
                text = {
                    Column {
                        ADDONS.forEach { a ->
                            Text(
                                a,
                                Modifier
                                    .fillMaxWidth()
                                    .clickable {
                                        addon = a
                                        addonPickerOpen = false
                                    }
                                    .padding(vertical = 10.dp),
                            )
                        }
                    }
                },
                confirmButton = {
                    TextButton(onClick = { addonPickerOpen = false }) { Text("إلغاء") }
                },
            )
        }
        OutlinedTextField(
            value = days,
            onValueChange = { days = it.filter(Char::isDigit) },
            label = { Text("المدة بالأيام (0 = دائم)") },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            modifier = Modifier.fillMaxWidth(),
        )
        Button(onClick = {
            error = null
            code = null
            try {
                code = adminIssue(
                    vault.get("license_key")!!,
                    deviceId.trim(),
                    addon,
                    days.toUIntOrNull() ?: 0u,
                )
            } catch (e: Exception) {
                error = e.message
            }
        }) { Text("إصدار الرمز") }

        code?.let { issuedCode ->
            Text("الرمز (أرسله للعميل):", style = MaterialTheme.typography.titleSmall)
            SelectionContainer { Text(issuedCode, style = MaterialTheme.typography.bodySmall) }
            Button(onClick = {
                val send = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_TEXT, issuedCode)
                }
                ctx.startActivity(Intent.createChooser(send, null))
            }) { Text("مشاركة الرمز") }

            // Seal this add-on's pack with the code just issued: the same
            // code is the pack's key material, so only this buyer can open
            // it. Packs ship as plaintext assets in THIS admin app only.
            val packAsset = "packs/$addon.json"
            val hasPack = runCatching {
                ctx.assets.open(packAsset).close()
            }.isSuccess
            if (hasPack) {
                Button(onClick = {
                    error = null
                    try {
                        val plain = ctx.assets.open(packAsset).readBytes()
                        val sealed = adminSealPack(issuedCode, plain)
                        val dir = java.io.File(ctx.cacheDir, "sealed").apply { mkdirs() }
                        val out = java.io.File(dir, "$addon.arapack")
                        out.writeBytes(sealed)
                        val uri = androidx.core.content.FileProvider.getUriForFile(
                            ctx, "ai.ara.admin.fileprovider", out,
                        )
                        val send = Intent(Intent.ACTION_SEND).apply {
                            type = "application/octet-stream"
                            putExtra(Intent.EXTRA_STREAM, uri)
                            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                        }
                        ctx.startActivity(Intent.createChooser(send, null))
                    } catch (e: Exception) {
                        error = e.message
                    }
                }) { Text("ختم حزمة «$addon» بهذا الرمز ومشاركتها") }
                Text(
                    "أرسل ملف الحزمة المختوم للعميل مع الرمز؛ العميل يثبّته من شاشة المتجر.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
        error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
    }
}
