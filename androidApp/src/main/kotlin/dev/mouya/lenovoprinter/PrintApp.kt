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
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.FloatingNavigationBar
import top.yukonga.miuix.kmp.basic.FloatingNavigationBarItem
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.NumberPicker
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Switch
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextButton
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.basic.TopAppBar
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.Device
import top.yukonga.miuix.kmp.icon.symbol.Print
import top.yukonga.miuix.kmp.icon.symbol.Printer
import top.yukonga.miuix.kmp.icon.symbol.Recent
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme

private enum class AppTab {
    Print,
    Devices,
    Jobs,
}

private val paperSizes = listOf(
    "A4",
    "Letter",
    "Legal",
    "Executive",
    "A5",
    "A6",
    "B5",
    "JIS B5",
    "B6",
    "C5",
    "DL",
    "COM-10",
    "Monarch",
    "Photo 4 × 6",
    "Postcard",
    "Dhao",
    "You4",
    "Folio",
)

private val resolutions = listOf("300 dpi", "600 dpi", "1200 dpi", "HQ1200A", "HQ1200B")

private val mediaTypes = listOf(
    "Plain paper",
    "Thin paper",
    "Thick paper",
    "Thicker paper",
    "Bond paper",
    "Transparency",
    "Envelope",
    "Thick envelope",
    "Thin envelope",
    "Recycled",
)

@Composable
fun PrintApp() {
    val context = LocalContext.current
    val preferences = remember(context) {
        context.getSharedPreferences("local_print_settings", Context.MODE_PRIVATE)
    }
    var selectedTab by rememberSaveable { mutableIntStateOf(AppTab.Print.ordinal) }
    var selectedDocumentUri by rememberSaveable {
        mutableStateOf(preferences.getString("document_uri", null))
    }
    var selectedDocumentName by rememberSaveable {
        mutableStateOf(preferences.getString("document_name", null))
    }
    var addressDraft by rememberSaveable { mutableStateOf("") }
    var savedAddress by rememberSaveable {
        mutableStateOf(preferences.getString("printer_address", null))
    }
    var deviceMessage by rememberSaveable { mutableStateOf<String?>(null) }
    var discoveryMessage by rememberSaveable { mutableStateOf<String?>(null) }
    var discoveredPrinter by remember { mutableStateOf<PrinterServiceSelection?>(null) }
    var paperIndex by rememberSaveable {
        mutableIntStateOf(preferences.getInt("paper_index", 0).coerceIn(paperSizes.indices))
    }
    var resolutionIndex by rememberSaveable {
        mutableIntStateOf(preferences.getInt("resolution_index", 1).coerceIn(resolutions.indices))
    }
    var mediaIndex by rememberSaveable {
        mutableIntStateOf(preferences.getInt("media_index", 0).coerceIn(mediaTypes.indices))
    }
    var copies by rememberSaveable {
        mutableIntStateOf(preferences.getInt("copies", 1).coerceIn(1, 999))
    }
    var tonerSave by rememberSaveable {
        mutableStateOf(preferences.getBoolean("toner_save", false))
    }

    LaunchedEffect(
        selectedDocumentUri,
        selectedDocumentName,
        savedAddress,
        paperIndex,
        resolutionIndex,
        mediaIndex,
        copies,
        tonerSave,
    ) {
        preferences.edit()
            .putString("document_uri", selectedDocumentUri)
            .putString("document_name", selectedDocumentName)
            .putString("printer_address", savedAddress)
            .putInt("paper_index", paperIndex)
            .putInt("resolution_index", resolutionIndex)
            .putInt("media_index", mediaIndex)
            .putInt("copies", copies)
            .putBoolean("toner_save", tonerSave)
            .apply()
    }

    val discoverPrinter = rememberSystemPrinterPicker(
        onSelected = {
            discoveredPrinter = it
            discoveryMessage = "Service selected. Connection has not been tested."
        },
        onStatus = { discoveryMessage = it },
    )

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
                    icon = MiuixIcons.Symbol.Print.toImageVector(),
                    label = "Print",
                )
                FloatingNavigationBarItem(
                    selected = tab == AppTab.Devices,
                    onClick = { selectedTab = AppTab.Devices.ordinal },
                    icon = MiuixIcons.Symbol.Device.toImageVector(),
                    label = "Devices",
                )
                FloatingNavigationBarItem(
                    selected = tab == AppTab.Jobs,
                    onClick = { selectedTab = AppTab.Jobs.ordinal },
                    icon = MiuixIcons.Symbol.Recent.toImageVector(),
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
                    documentUri = selectedDocumentUri,
                    printerAddress = savedAddress,
                    discoveredPrinter = discoveredPrinter,
                    paperIndex = paperIndex,
                    resolutionIndex = resolutionIndex,
                    mediaIndex = mediaIndex,
                    copies = copies,
                    tonerSave = tonerSave,
                    onPaperChange = { paperIndex = it },
                    onResolutionChange = { resolutionIndex = it },
                    onMediaChange = { mediaIndex = it },
                    onCopiesChange = { copies = it },
                    onTonerSaveChange = { tonerSave = it },
                    onChooseDocument = {
                        documentPicker.launch(arrayOf("application/pdf", "image/*"))
                    },
                )
                AppTab.Devices -> DevicesScreen(
                    addressDraft = addressDraft,
                    savedAddress = savedAddress,
                    message = deviceMessage,
                    discoveredPrinter = discoveredPrinter,
                    discoveryMessage = discoveryMessage,
                    onDiscoverPrinter = discoverPrinter,
                    onClearDiscoveredPrinter = {
                        discoveredPrinter = null
                        discoveryMessage = "Selected service cleared."
                    },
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
    documentUri: String?,
    printerAddress: String?,
    discoveredPrinter: PrinterServiceSelection?,
    paperIndex: Int,
    resolutionIndex: Int,
    mediaIndex: Int,
    copies: Int,
    tonerSave: Boolean,
    onPaperChange: (Int) -> Unit,
    onResolutionChange: (Int) -> Unit,
    onMediaChange: (Int) -> Unit,
    onCopiesChange: (Int) -> Unit,
    onTonerSaveChange: (Boolean) -> Unit,
    onChooseDocument: () -> Unit,
) {
    SmallTitle(text = "Printer")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = when {
                    discoveredPrinter != null -> "Printer service selected"
                    printerAddress != null -> "Address saved"
                    else -> "No printer selected"
                },
                style = MiuixTheme.textStyles.title2,
            )
            Text(
                text = discoveredPrinter?.let {
                    it.hostAddress + ":" + it.port + " · " + it.serviceType
                } ?: printerAddress
                    ?: "Choose a printer service or enter its local address in Devices.",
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
                    imageVector = MiuixIcons.Symbol.Printer.toImageVector(),
                    contentDescription = null,
                )
                Text(if (selectedDocumentName == null) "Choose document" else "Change document")
            }
        }
    }

    if (documentUri != null && selectedDocumentName != null) {
        DocumentPreviewCard(
            uriString = documentUri,
            displayName = selectedDocumentName,
        )
    }

    SmallTitle(text = "Print settings")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SettingPicker(
                    title = "Paper",
                    value = paperIndex,
                    labels = paperSizes,
                    onValueChange = onPaperChange,
                    modifier = Modifier.weight(1f),
                )
                SettingPicker(
                    title = "Resolution",
                    value = resolutionIndex,
                    labels = resolutions,
                    onValueChange = onResolutionChange,
                    modifier = Modifier.weight(1f),
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SettingPicker(
                    title = "Media",
                    value = mediaIndex,
                    labels = mediaTypes,
                    onValueChange = onMediaChange,
                    modifier = Modifier.weight(1f),
                )
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text("Copies", style = MiuixTheme.textStyles.body2)
                    NumberPicker(
                        value = copies,
                        onValueChange = onCopiesChange,
                        range = 1..999,
                        visibleItemCount = 3,
                        itemHeight = 36.dp,
                        textStyle = MiuixTheme.textStyles.title3,
                    )
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    Text("Toner save", style = MiuixTheme.textStyles.body1)
                    Text(
                        "Use less toner",
                        style = MiuixTheme.textStyles.footnote1,
                        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                }
                Switch(
                    checked = tonerSave,
                    onCheckedChange = onTonerSaveChange,
                )
            }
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
            printerAddress == null && discoveredPrinter == null -> "Choose a printer before continuing."
            else -> "The print engine and transport are not enabled yet."
        },
        style = MiuixTheme.textStyles.footnote1,
        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
    )
}

@Composable
private fun SettingPicker(
    title: String,
    value: Int,
    labels: List<String>,
    onValueChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(title, style = MiuixTheme.textStyles.body2)
        NumberPicker(
            value = value,
            onValueChange = onValueChange,
            range = labels.indices,
            label = { index -> labels[index] },
            visibleItemCount = 3,
            itemHeight = 36.dp,
            textStyle = MiuixTheme.textStyles.title3,
        )
    }
}

@Composable
private fun DevicesScreen(
    addressDraft: String,
    savedAddress: String?,
    message: String?,
    discoveredPrinter: PrinterServiceSelection?,
    discoveryMessage: String?,
    onDiscoverPrinter: () -> Unit,
    onClearDiscoveredPrinter: () -> Unit,
    onAddressChange: (String) -> Unit,
    onSaveAddress: () -> Unit,
    onClearAddress: () -> Unit,
) {
    SmallTitle(text = "Network printer")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                text = discoveredPrinter?.name ?: "Choose a printer service",
                style = MiuixTheme.textStyles.title2,
            )
            if (discoveredPrinter != null) {
                Text(
                    text = discoveredPrinter.hostAddress + ":" + discoveredPrinter.port,
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
                Text(
                    text = discoveredPrinter.serviceType,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
                TextButton(
                    text = "Clear selected service",
                    onClick = onClearDiscoveredPrinter,
                )
            } else {
                Text(
                    text = "The Android system picker will show services that advertise the generic printer service type.",
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
            Button(
                onClick = onDiscoverPrinter,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("Choose from network")
            }
            if (discoveryMessage != null) {
                Text(
                    text = discoveryMessage,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }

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
