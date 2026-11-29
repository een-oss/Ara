package ai.ara.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp

private data class MoreRow(
    val tab: Tab,
    val title: Int,
    val subtitle: Int,
)

private val moreRows = listOf(
    MoreRow(Tab.Linking, R.string.tab_linking, R.string.more_linking_subtitle),
    MoreRow(Tab.Skills, R.string.tab_skills, R.string.more_skills_subtitle),
    MoreRow(Tab.Security, R.string.tab_security, R.string.more_security_subtitle),
    MoreRow(Tab.Settings, R.string.tab_settings, R.string.more_settings_subtitle),
)

/**
 * The "More" menu: a short, labelled list of the three secondary screens.
 * Replaces the old seven-item bottom bar, which squeezed every label into
 * an unreadable strip — here each destination gets a full row with its
 * icon, name and a one-line description.
 */
@Composable
fun MoreScreen(onOpen: (Tab) -> Unit) {
    LazyColumn(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Text(
                stringResource(R.string.tab_more),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(top = 16.dp, bottom = 2.dp),
            )
        }
        items(moreRows) { row ->
            Card(Modifier.fillMaxWidth().clickable { onOpen(row.tab) }) {
                Row(
                    Modifier.fillMaxWidth().padding(16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Icon(
                        painterResource(row.tab.icon),
                        contentDescription = null,
                        modifier = Modifier.size(26.dp),
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(row.title), style = MaterialTheme.typography.titleMedium)
                        Text(
                            stringResource(row.subtitle),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Icon(
                        Icons.AutoMirrored.Filled.KeyboardArrowRight,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
        item { Text("", Modifier.padding(bottom = 24.dp)) }
    }
}

/** "Linking": the connected accounts (GitHub, Telegram, ...) on their own screen. */
@Composable
fun LinkingScreen(bridge: CoreBridge) {
    var strictOffline by androidx.compose.runtime.remember { androidx.compose.runtime.mutableStateOf(false) }
    androidx.compose.runtime.LaunchedEffect(Unit) { strictOffline = bridge.io { strictOffline() } }
    Column(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp)
            .verticalScroll(androidx.compose.foundation.rememberScrollState()),
    ) {
        Text(
            stringResource(R.string.tab_linking),
            style = MaterialTheme.typography.headlineSmall,
            modifier = Modifier.padding(top = 16.dp, bottom = 8.dp),
        )
        ConnectedAccountsSection(bridge, strictOffline)
    }
}
