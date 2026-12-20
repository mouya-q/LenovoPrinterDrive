package dev.mouya.lenovoprinter

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import android.util.Patterns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Devices
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Print
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.FloatingNavigationBar
import top.yukonga.miuix.kmp.basic.FloatingNavigationBarItem
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextButton
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.basic.TopAppBar
import top.yukonga.miuix.kmp.theme.MiuixTheme

private enum class AppTab(val title: String) {
    Print("Print"),
    Devices("Devices"),
    Jobs("Jobs"),
}

@Composable
fun PrintApp() {
    val context = LocalContext.current
    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    var selectedDocumentUri by rememberSaveable { mutableStateOf<String?>(null) }
    var selectedDocumentName by rememberSaveable { mutableStateOf<String?>(null) }
    var addressDraft by rememberSaveable { mutableStateOf("") }
    var savedAddress by rememberSaveable { mutableStateOf<String?>(null) }
    var deviceMessage by rememberSaveable { mutableStateOf<String?>(null) }

    val documentPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri: Uri? ->
        if (uri != null) {
            runCatching {
                context.contentResolver.takePersistableUriPermission(
                    uri,
                    Intent.FLAG_GRANT_READ_URI_PERMISSION,
                )
            }
            selectedDocumentUri = uri.toString()
            selectedDocumentName = queryDisplayName(context, uri)
        }
    }

    val tab = AppTab.entries[selectedTab.coerceIn(0, AppTab.entries.lastIndex)]

    Scaffold(
        topBar = {
            TopAppBar(
                title = "Lenovo Print",
                expandable = false,
                subtitle = when (tab) {
                    AppTab.Print -> "Local printing"
                    AppTab.Devices -> "Printer setup"
                    AppTab.Jobs -> "Print queue"
                },
            )
        },
        bottomBar = {
            FloatingNavigationBar {
                FloatingNavigationBarItem(
                    selected = tab == AppTab.Print,
                    onClick = { selectedTab = AppTab.Print.ordinal },
                    icon = Icons.Filled.Print,
                    label = "Print",
                )
                FloatingNavigationBarItem(
                    selected = tab == AppTab.Devices,
                    onClick = { selectedTab = AppTab.Devices.ordinal },
                    icon = Icons.Filled.Devices,
                    label = "Devices",
                )
                FloatingNavigationBarItem(
                    selected = tab == AppTab.Jobs,
                    onClick = { selectedTab = AppTab.Jobs.ordinal },
                    icon = Icons.Filled.History,
                    label = "Jobs",
                )
            }
        },
    ) { contentPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(contentPadding)
                .consumeWindowInsets(contentPadding)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 22.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            when (tab) {
                AppTab.Print -> PrintScreen(
                    selectedDocumentName = selectedDocumentName,
                    hasDocument = selectedDocumentUri != null,
                    printerAddress = savedAddress,
                    onChooseDocument = {
                        documentPicker.launch(arrayOf("application/pdf", "image/*"))
                    },
                )
                AppTab.Devices -> DevicesScreen(
                    addressDraft = addressDraft,
                    savedAddress = savedAddress,
                    message = deviceMessage,
                    onAddressChange = {
                        addressDraft = it
                        deviceMessage = null
                    },
                    onSaveAddress = {
                        val address = addressDraft.trim()
                        if (Patterns.IP_ADDRESS.matcher(address).matches()) {
                            savedAddress = address
                            deviceMessage = "Address saved on this device. Connection has not been tested."
                        } else {
                            deviceMessage = "Enter a valid IPv4 or IPv6 address."
                        }
                    },
                    onClearAddress = {
                        savedAddress = null
                        deviceMessage = "Saved address cleared."
                    },
                )
                AppTab.Jobs -> JobsScreen()
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}

@Composable
private fun PrintScreen(
    selectedDocumentName: String?,
    hasDocument: Boolean,
    printerAddress: String?,
    onChooseDocument: () -> Unit,
) {
    SmallTitle(text = "Printer")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = if (printerAddress == null) "No printer address saved" else "Address saved",
                style = MiuixTheme.textStyles.title2,
            )
            Text(
                text = printerAddress ?: "Add the printer's local network address in Devices.",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    }

    SmallTitle(text = "Document")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (selectedDocumentName == null) {
                Text(
                    text = "Choose a PDF or image",
                    style = MiuixTheme.textStyles.title2,
                )
                Text(
                    text = "The file stays on your device. No account or cloud upload is used.",
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            } else {
                Text(
                    text = selectedDocumentName,
                    style = MiuixTheme.textStyles.title2,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = "Ready for print settings",
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
            Button(
                onClick = onChooseDocument,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Icon(
                    imageVector = Icons.Filled.Print,
                    contentDescription = null,
                )
                Text(if (selectedDocumentName == null) "Choose document" else "Change document")
            }
        }
    }

    SmallTitle(text = "Print settings")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            SettingLine(title = "Paper", value = "A4")
            SettingLine(title = "Resolution", value = "600 dpi")
            SettingLine(title = "Media", value = "Plain paper")
            SettingLine(title = "Copies", value = "1")
        }
    }

    Button(
        onClick = {},
        enabled = false,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Text("Print")
    }
    Text(
        text = when {
            !hasDocument -> "Choose a document to continue."
            selectedDocumentName == null -> "The selected file name could not be read."
            printerAddress == null -> "Add a printer address before printing."
            else -> "The Android print pipeline is being connected to the verified M7206W engine."
        },
        style = MiuixTheme.textStyles.footnote1,
        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
    )
}

@Composable
private fun DevicesScreen(
    addressDraft: String,
    savedAddress: String?,
    message: String?,
    onAddressChange: (String) -> Unit,
    onSaveAddress: () -> Unit,
    onClearAddress: () -> Unit,
) {
    SmallTitle(text = "Local printer")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text("Lenovo M7206W", style = MiuixTheme.textStyles.title2)
            Text(
                text = savedAddress ?: "No address saved",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
            TextField(
                value = addressDraft,
                onValueChange = onAddressChange,
                modifier = Modifier.fillMaxWidth(),
                label = "Printer IP address",
                singleLine = true,
            )
            Button(
                onClick = onSaveAddress,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("Save address")
            }
            if (savedAddress != null) {
                TextButton(
                    text = "Clear saved address",
                    onClick = onClearAddress,
                )
            }
            if (message != null) {
                Text(
                    text = message,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }

    SmallTitle(text = "Connection")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("Manual address setup", style = MiuixTheme.textStyles.title2)
            Text(
                text = "Discovery and connection checks are not enabled yet. Saving an address only stores it in the current app state.",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    }
}

@Composable
private fun JobsScreen() {
    SmallTitle(text = "Recent jobs")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("No print jobs", style = MiuixTheme.textStyles.title2)
            Text(
                text = "Jobs will appear here after the local print pipeline is connected.",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    }
}

@Composable
private fun SettingLine(title: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, style = MiuixTheme.textStyles.body2)
        Text(
            text = value,
            style = MiuixTheme.textStyles.body2,
            color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
        )
    }
}

private fun queryDisplayName(context: Context, uri: Uri): String {
    val name = context.contentResolver.query(
        uri,
        arrayOf(OpenableColumns.DISPLAY_NAME),
        null,
        null,
        null,
    )?.use { cursor ->
        if (cursor.moveToFirst()) cursor.getString(0) else null
    }
    return name ?: uri.lastPathSegment?.substringAfterLast('/') ?: "Selected document"
}
