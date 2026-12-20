package dev.mouya.lenovoprinter

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.graphics.pdf.PdfRenderer
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.min
import kotlin.math.roundToInt

internal data class DocumentPreview(
    val bitmap: Bitmap,
    val pageCount: Int,
    val isPdf: Boolean,
)

private sealed interface PreviewState {
    data object Loading : PreviewState
    data class Ready(val preview: DocumentPreview) : PreviewState
    data object Failed : PreviewState
}

@Composable
internal fun DocumentPreviewCard(
    uriString: String,
    displayName: String,
) {
    val context = LocalContext.current
    val state by produceState<PreviewState>(
        initialValue = PreviewState.Loading,
        key1 = uriString,
        key2 = displayName,
    ) {
        value = PreviewState.Loading
        value = runCatching {
            withContext(Dispatchers.IO) {
                loadDocumentPreview(context, Uri.parse(uriString), displayName)
            }
        }.fold(
            onSuccess = { PreviewState.Ready(it) },
            onFailure = { PreviewState.Failed },
        )
    }

    when (val current = state) {
        PreviewState.Loading -> {
            Card(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = "Loading preview",
                    modifier = Modifier.padding(18.dp),
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }

        is PreviewState.Ready -> {
            DisposableEffect(current.preview.bitmap) {
                val bitmap = current.preview.bitmap
                onDispose {
                    if (!bitmap.isRecycled) {
                        bitmap.recycle()
                    }
                }
            }
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Image(
                        bitmap = current.preview.bitmap.asImageBitmap(),
                        contentDescription = "Preview of $displayName",
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(max = 380.dp),
                        contentScale = ContentScale.Fit,
                    )
                    Text(
                        text = if (current.preview.isPdf) {
                            "PDF · " + current.preview.pageCount + " pages"
                        } else {
                            "Image · 1 page"
                        },
                        style = MiuixTheme.textStyles.footnote1,
                        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                }
            }
        }

        PreviewState.Failed -> {
            Card(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = "Preview unavailable. The file is still selected.",
                    modifier = Modifier.padding(18.dp),
                    style = MiuixTheme.textStyles.body2,
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
            }
        }
    }
}

private fun loadDocumentPreview(
    context: Context,
    uri: Uri,
    displayName: String,
): DocumentPreview {
    val resolver = context.contentResolver
    val isPdf = resolver.getType(uri) == "application/pdf" || displayName.endsWith(".pdf", ignoreCase = true)
    return if (isPdf) {
        loadPdfPreview(context, uri)
    } else {
        loadImagePreview(context, uri)
    }
}

private fun loadPdfPreview(context: Context, uri: Uri): DocumentPreview {
    val descriptor = context.contentResolver.openFileDescriptor(uri, "r")
        ?: error("Cannot open document")

    return descriptor.use { parcelFileDescriptor: ParcelFileDescriptor ->
        PdfRenderer(parcelFileDescriptor).use { renderer ->
            require(renderer.pageCount > 0) { "PDF has no pages" }
            renderer.openPage(0).use { page ->
                val scale = min(
                    2f,
                    min(1200f / page.width.toFloat(), 1600f / page.height.toFloat()),
                ).coerceAtLeast(0.1f)
                val width = (page.width * scale).roundToInt().coerceAtLeast(1)
                val height = (page.height * scale).roundToInt().coerceAtLeast(1)
                val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
                bitmap.eraseColor(android.graphics.Color.WHITE)
                val matrix = Matrix().apply { setScale(scale, scale) }
                page.render(
                    bitmap,
                    null,
                    matrix,
                    PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY,
                )
                DocumentPreview(bitmap = bitmap, pageCount = renderer.pageCount, isPdf = true)
            }
        }
    }
}

private fun loadImagePreview(context: Context, uri: Uri): DocumentPreview {
    val resolver = context.contentResolver
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    resolver.openInputStream(uri).use { stream ->
        requireNotNull(stream) { "Cannot open image" }
        BitmapFactory.decodeStream(stream, null, bounds)
    }
    require(bounds.outWidth > 0 && bounds.outHeight > 0) { "Invalid image" }

    var sampleSize = 1
    while (
        bounds.outWidth / sampleSize > 1600 ||
        bounds.outHeight / sampleSize > 1600
    ) {
        sampleSize *= 2
    }

    val options = BitmapFactory.Options().apply {
        inSampleSize = sampleSize
        inPreferredConfig = Bitmap.Config.ARGB_8888
    }
    val bitmap = resolver.openInputStream(uri).use { stream ->
        requireNotNull(stream) { "Cannot open image" }
        BitmapFactory.decodeStream(stream, null, options)
    } ?: error("Cannot decode image")

    return DocumentPreview(bitmap = bitmap, pageCount = 1, isPdf = false)
}
