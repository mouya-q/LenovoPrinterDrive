package dev.mouya.lenovoprinter

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.print.PrintAttributes
import android.print.PrintJob
import android.print.PrintManager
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
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.NavigationBar
import top.yukonga.miuix.kmp.basic.NavigationBarItem
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.SmallTitle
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
    var printMessage by rememberSaveable { mutableStateOf<String?>(null) }
    var discoveryMessage by remember { mutableStateOf<String?>(null) }
    var discoveredPrinter by remember { mutableStateOf<PrinterServiceSelection?>(null) }

    LaunchedEffect(selectedDocumentUri, selectedDocumentName, savedAddress) {
        preferences.edit()
            .putString("document_uri", selectedDocumentUri)
            .putString("document_name", selectedDocumentName)
            .putString("printer_address", savedAddress)
            .apply()
    }

    val discoverPrinter = rememberSystemPrinterPicker(
        onSelected = {
            discoveredPrinter = it
            discoveryMessage = "已选择服务，尚未验证连接。"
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
            printMessage = null
        }
    }

    val startSystemPrint: () -> Unit = {
        val uriString = selectedDocumentUri
        val displayName = selectedDocumentName
        if (uriString.isNullOrBlank() || displayName.isNullOrBlank()) {
            printMessage = "请先选择文件。"
        } else {
            val manager = runCatching {
                context.getSystemService(PrintManager::class.java)
            }.getOrNull()
            if (manager == null) {
                printMessage = "当前设备没有可用的 Android 打印服务。"
            } else {
                runCatching {
                    val attributes = PrintAttributes.Builder()
                        .setMediaSize(PrintAttributes.MediaSize.ISO_A4)
                        .setResolution(
                            PrintAttributes.Resolution(
                                "lenovo-local-300dpi",
                                "300 dpi",
                                300,
                                300,
                            ),
                        )
                        .setColorMode(PrintAttributes.COLOR_MODE_MONOCHROME)
                        .build()
                    manager.print(
                        displayName,
                        LocalDocumentPrintAdapter(
                            context.contentResolver,
                            Uri.parse(uriString),
                            displayName,
                        ),
                        attributes,
                    )
                }.onSuccess {
                    printMessage = "已打开系统打印预览。请在系统界面选择本地打印机并确认。"
                }.onFailure { error ->
                    printMessage = "无法启动系统打印：" + (error.message ?: "未知错误")
                }
            }
        }
    }

    val tab = AppTab.entries[selectedTab.coerceIn(0, AppTab.entries.lastIndex)]

    Scaffold(
        topBar = {
            TopAppBar(
                title = "联想打印",
                expandable = false,
                subtitle = when (tab) {
                    AppTab.Print -> "本地文档打印"
                    AppTab.Devices -> "打印机设置"
                    AppTab.Jobs -> "打印任务"
                },
            )
        },
        bottomBar = {
            NavigationBar(color = MiuixTheme.colorScheme.surface) {
                NavigationBarItem(
                    selected = tab == AppTab.Print,
                    onClick = { selectedTab = AppTab.Print.ordinal },
                    icon = MiuixIcons.Symbol.Print.toImageVector(),
                    label = "打印",
                )
                NavigationBarItem(
                    selected = tab == AppTab.Devices,
                    onClick = { selectedTab = AppTab.Devices.ordinal },
                    icon = MiuixIcons.Symbol.Device.toImageVector(),
                    label = "设备",
                )
                NavigationBarItem(
                    selected = tab == AppTab.Jobs,
                    onClick = { selectedTab = AppTab.Jobs.ordinal },
                    icon = MiuixIcons.Symbol.Recent.toImageVector(),
                    label = "任务",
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
                    documentUri = selectedDocumentUri,
                    printMessage = printMessage,
                    onChooseDocument = {
                        documentPicker.launch(arrayOf("application/pdf", "image/*"))
                    },
                    onStartPrint = startSystemPrint,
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
                        discoveryMessage = "已清除所选服务。"
                    },
                    onAddressChange = {
                        addressDraft = it
                        deviceMessage = null
                    },
                    onSaveAddress = {
                        val address = addressDraft.trim()
                        if (Patterns.IP_ADDRESS.matcher(address).matches()) {
                            savedAddress = address
                            deviceMessage = "地址已保存在本机，尚未测试连接。"
                        } else {
                            deviceMessage = "请输入有效的 IPv4 或 IPv6 地址。"
                        }
                    },
                    onClearAddress = {
                        savedAddress = null
                        deviceMessage = "已清除本机保存的地址。"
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
    documentUri: String?,
    printMessage: String?,
    onChooseDocument: () -> Unit,
    onStartPrint: () -> Unit,
) {
    SmallTitle(text = "文档")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (selectedDocumentName == null) {
                Text("选择 PDF 或图片", style = MiuixTheme.textStyles.title2)
                Text(
                    "从本机文件中选择文档，不需要登录账号。",
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            } else {
                Text(
                    selectedDocumentName,
                    style = MiuixTheme.textStyles.title2,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    "文件已选中",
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
                Text(if (selectedDocumentName == null) "选择文档" else "更换文档")
            }
        }
    }

    if (documentUri != null && selectedDocumentName != null) {
        DocumentPreviewCard(
            uriString = documentUri,
            displayName = selectedDocumentName,
        )
    }

    SmallTitle(text = "打印方式")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("Android 系统打印", style = MiuixTheme.textStyles.title2)
            Text(
                "PDF 会保留原始页面；图片会转换为 PDF。纸张、份数和打印机由系统打印界面管理。",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
            Text(
                "请在系统界面选择本地打印服务。应用不会自行上传文件；打印服务的数据处理方式由服务提供方决定。",
                style = MiuixTheme.textStyles.footnote1,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    }

    Button(
        onClick = onStartPrint,
        enabled = documentUri != null && selectedDocumentName != null,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Text("打开打印预览")
    }
    if (printMessage != null) {
        Text(
            text = printMessage,
            style = MiuixTheme.textStyles.footnote1,
            color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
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
    SmallTitle(text = "局域网发现")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                text = discoveredPrinter?.name ?: "选择网络打印机",
                style = MiuixTheme.textStyles.title2,
            )
            if (discoveredPrinter != null) {
                Text(
                    text = discoveredPrinter.hostAddress + ":" + discoveredPrinter.port,
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
                Text(
                    text = "服务类型：" + discoveredPrinter.serviceType,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
                TextButton(
                    text = "清除所选服务",
                    onClick = onClearDiscoveredPrinter,
                )
            } else {
                Text(
                    "通过 Android 系统选择器查找广播通用打印服务的设备。",
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
            Button(
                onClick = onDiscoverPrinter,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("选择局域网打印机")
            }
            if (discoveryMessage != null) {
                Text(
                    discoveryMessage,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }

    SmallTitle(text = "联想 M7206W")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                text = savedAddress ?: "尚未保存打印机地址",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
            TextField(
                value = addressDraft,
                onValueChange = onAddressChange,
                modifier = Modifier.fillMaxWidth(),
                label = "打印机 IP 地址",
                singleLine = true,
            )
            Button(
                onClick = onSaveAddress,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("保存地址")
            }
            if (savedAddress != null) {
                TextButton(
                    text = "清除保存的地址",
                    onClick = onClearAddress,
                )
            }
            if (message != null) {
                Text(
                    message,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }

    SmallTitle(text = "直连状态")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("专用打印通道尚未启用", style = MiuixTheme.textStyles.title2)
            Text(
                "目前已完成服务发现和地址保存。M7206W 的网络传输协议仍在验证，应用不会把实验性数据发送给打印机。当前可通过 Android 系统打印服务打印。",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    }
}

@Composable
private fun JobsScreen() {
    val context = LocalContext.current
    val manager = remember(context) {
        runCatching { context.getSystemService(PrintManager::class.java) }.getOrNull()
    }
    var jobs by remember(manager) { mutableStateOf(emptyList<PrintJob>()) }
    var refreshMessage by remember { mutableStateOf<String?>(null) }

    fun refreshJobs() {
        jobs = runCatching { manager?.printJobs.orEmpty() }
            .getOrDefault(emptyList())
        refreshMessage = if (manager == null) {
            "当前设备没有可用的系统打印服务。"
        } else {
            null
        }
    }

    LaunchedEffect(manager) {
        refreshJobs()
    }

    SmallTitle(text = "最近任务")
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text("系统打印任务", style = MiuixTheme.textStyles.title2)
            Text(
                "这里只显示由本应用创建的 Android 打印任务。任务状态由系统打印服务更新。",
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
            Button(
                onClick = ::refreshJobs,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("刷新任务")
            }
            if (refreshMessage != null) {
                Text(
                    refreshMessage,
                    style = MiuixTheme.textStyles.footnote1,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }

    if (jobs.isEmpty()) {
        Card(modifier = Modifier.fillMaxWidth()) {
            Text(
                "暂无打印任务",
                modifier = Modifier.padding(18.dp),
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        }
    } else {
        jobs.asReversed().forEach { job ->
            PrintJobCard(job = job, onChanged = ::refreshJobs)
        }
    }
}

@Composable
private fun PrintJobCard(
    job: PrintJob,
    onChanged: () -> Unit,
) {
    val label = job.info.label?.toString()?.ifBlank { "未命名任务" } ?: "未命名任务"
    val status = when {
        job.isBlocked -> "等待处理"
        job.isQueued -> "排队中"
        job.isStarted -> "正在打印"
        job.isCompleted -> "已完成"
        job.isFailed -> "失败"
        job.isCancelled -> "已取消"
        else -> "准备中"
    }

    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Text(
                label,
                style = MiuixTheme.textStyles.title2,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                status,
                style = MiuixTheme.textStyles.body2,
                color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
            when {
                job.isFailed -> TextButton(
                    text = "重新提交",
                    onClick = {
                        runCatching { job.restart() }
                        onChanged()
                    },
                )
                job.isQueued || job.isStarted || job.isBlocked -> TextButton(
                    text = "取消任务",
                    onClick = {
                        runCatching { job.cancel() }
                        onChanged()
                    },
                )
            }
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
    return name ?: uri.lastPathSegment?.substringAfterLast('/') ?: "所选文档"
}
