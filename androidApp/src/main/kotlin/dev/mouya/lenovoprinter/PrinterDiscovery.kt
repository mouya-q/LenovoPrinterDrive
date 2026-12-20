package dev.mouya.lenovoprinter

import android.net.nsd.DiscoveryRequest
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ext.SdkExtensions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicBoolean

internal data class PrinterServiceSelection(
    val name: String,
    val serviceType: String,
    val hostAddress: String,
    val port: Int,
)

private const val PRINTER_SERVICE_TYPE = "_printer._tcp."

@Composable
internal fun rememberSystemPrinterPicker(
    onSelected: (PrinterServiceSelection) -> Unit,
    onStatus: (String) -> Unit,
): () -> Unit {
    val context = LocalContext.current
    val manager = remember(context) {
        runCatching {
            context.getSystemService(NsdManager::class.java)
        }.getOrNull()
    }
    val latestOnSelected by rememberUpdatedState(onSelected)
    val latestOnStatus by rememberUpdatedState(onStatus)
    val callbackExecutor = remember {
        Executor { command -> Handler(Looper.getMainLooper()).post(command) }
    }
    var activeCallback by remember {
        mutableStateOf<NsdManager.ServiceInfoCallback?>(null)
    }

    DisposableEffect(manager) {
        onDispose {
            val callback = activeCallback
            if (callback != null && manager != null) {
                runCatching { manager.unregisterServiceInfoCallback(callback) }
            }
        }
    }

    return remember(manager, callbackExecutor) {
        {
            if (manager == null) {
                latestOnStatus(
                    "无法使用打印机发现服务，请检查网络权限或手动输入地址。",
                )
            } else if (!supportsSystemPrinterPicker()) {
                latestOnStatus(
                    "当前系统不支持打印机选择器，请手动输入打印机地址。",
                )
            } else if (activeCallback != null) {
                latestOnStatus("打印机选择器已打开。")
            } else {
                val selectionMade = AtomicBoolean(false)
                val callback = object : NsdManager.ServiceInfoCallback {
                    override fun onServiceInfoCallbackRegistrationFailed(errorCode: Int) {
                        activeCallback = null
                        latestOnStatus("打印机发现失败（" + errorCode + "）。")
                    }

                    override fun onServiceInfoCallbackUnregistered() {
                        activeCallback = null
                        if (!selectionMade.get()) {
                            latestOnStatus("已取消选择打印机。")
                        }
                    }

                    override fun onServiceLost() = Unit

                    override fun onServiceLost(serviceInfo: NsdServiceInfo) {
                        latestOnStatus("所选打印机服务已不可用。")
                    }

                    override fun onServiceUpdated(serviceInfo: NsdServiceInfo) {
                        val address = serviceInfo.hostAddresses.firstOrNull()?.hostAddress
                        if (address.isNullOrBlank()) {
                            latestOnStatus(
                                "所选服务未提供 IP 地址。",
                            )
                            return
                        }

                        selectionMade.set(true)
                        latestOnSelected(
                            PrinterServiceSelection(
                                name = serviceInfo.serviceName.orEmpty(),
                                serviceType = serviceInfo.serviceType.orEmpty(),
                                hostAddress = address,
                                port = serviceInfo.port,
                            ),
                        )
                        latestOnStatus(
                            "已选择服务，尚未测试连接和打印协议。",
                        )
                    }
                }

                activeCallback = callback
                latestOnStatus("请在 Android 系统选择器中选择打印机。")
                runCatching {
                    val request = DiscoveryRequest.Builder(PRINTER_SERVICE_TYPE)
                        .setFlags(DiscoveryRequest.FLAG_SHOW_PICKER)
                        .build()
                    manager.registerServiceInfoCallback(
                        request,
                        callbackExecutor,
                        callback,
                    )
                }.onFailure { failure ->
                    activeCallback = null
                    latestOnStatus(
                        "无法打开打印机发现服务：" + failure.message.orEmpty(),
                    )
                }
            }
        }
    }
}

private fun supportsSystemPrinterPicker(): Boolean {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return false
    return SdkExtensions.getExtensionVersion(Build.VERSION_CODES.TIRAMISU) >= 22
}
