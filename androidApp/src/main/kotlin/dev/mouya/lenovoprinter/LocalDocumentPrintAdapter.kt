package dev.mouya.lenovoprinter

import android.content.ContentResolver
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.pdf.PdfDocument
import android.graphics.pdf.PdfRenderer
import android.net.Uri
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import java.io.FileInputStream
import java.io.IOException
import java.util.concurrent.Executors
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt

internal class LocalDocumentPrintAdapter(
    private val resolver: ContentResolver,
    private val uri: Uri,
    private val displayName: String,
) : PrintDocumentAdapter() {
    private val worker = Executors.newSingleThreadExecutor { task ->
        Thread(task, "local-document-print").apply { isDaemon = true }
    }

    @Volatile
    private var isPdf = false

    @Volatile
    private var pageCount = 0

    @Volatile
    private var attributes: PrintAttributes? = null

    override fun onLayout(
        oldAttributes: PrintAttributes?,
        newAttributes: PrintAttributes,
        cancellationSignal: CancellationSignal,
        callback: LayoutResultCallback,
        extras: Bundle?,
    ) {
        worker.execute {
            try {
                if (cancellationSignal.isCanceled) {
                    callback.onLayoutCancelled()
                    return@execute
                }

                val pdf = resolver.getType(uri).equals("application/pdf", ignoreCase = true) ||
                    displayName.endsWith(".pdf", ignoreCase = true)
                val pages = if (pdf) readPdfPageCount() else 1
                if (cancellationSignal.isCanceled) {
                    callback.onLayoutCancelled()
                    return@execute
                }

                isPdf = pdf
                pageCount = pages
                attributes = newAttributes
                val info = PrintDocumentInfo.Builder(displayName)
                    .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
                    .setPageCount(pages)
                    .build()
                callback.onLayoutFinished(info, oldAttributes != newAttributes)
            } catch (error: Exception) {
                callback.onLayoutFailed(error.message ?: "无法读取所选文件")
            }
        }
    }

    override fun onWrite(
        pages: Array<PageRange>,
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal,
        callback: WriteResultCallback,
    ) {
        worker.execute {
            try {
                val selectedPages = selectPages(pages, pageCount)
                if (selectedPages.isEmpty()) {
                    destination.close()
                    callback.onWriteFinished(emptyArray())
                    return@execute
                }

                val completed = when {
                    cancellationSignal.isCanceled -> false
                    isPdf && selectedPages.size == pageCount &&
                        selectedPages.first() == 0 &&
                        selectedPages.last() == pageCount - 1 -> copyOriginalPdf(
                        destination,
                        cancellationSignal,
                    )
                    isPdf -> writeSelectedPdfPages(
                        selectedPages,
                        destination,
                        cancellationSignal,
                    )
                    else -> writeImageAsPdf(
                        destination,
                        cancellationSignal,
                    )
                }

                if (cancellationSignal.isCanceled || !completed) {
                    runCatching { destination.close() }
                    callback.onWriteCancelled()
                } else {
                    callback.onWriteFinished(pages)
                }
            } catch (error: Exception) {
                runCatching { destination.close() }
                callback.onWriteFailed(error.message ?: "生成打印文件失败")
            }
        }
    }

    override fun onFinish() {
        worker.shutdown()
    }

    private fun readPdfPageCount(): Int {
        val descriptor = resolver.openFileDescriptor(uri, "r")
            ?: throw IOException("无法打开 PDF 文件")
        return descriptor.use { file ->
            PdfRenderer(file).use { renderer ->
                require(renderer.pageCount > 0) { "PDF 文件没有页面" }
                renderer.pageCount
            }
        }
    }

    private fun copyOriginalPdf(
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal,
    ): Boolean {
        val input = resolver.openInputStream(uri)
            ?: throw IOException("无法读取 PDF 文件")
        input.use { source ->
            ParcelFileDescriptor.AutoCloseOutputStream(destination).use { output ->
                val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
                while (true) {
                    if (cancellationSignal.isCanceled) return false
                    val count = source.read(buffer)
                    if (count < 0) break
                    output.write(buffer, 0, count)
                }
                output.flush()
            }
        }
        return !cancellationSignal.isCanceled
    }

    private fun writeSelectedPdfPages(
        selectedPages: List<Int>,
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal,
    ): Boolean {
        val descriptor = resolver.openFileDescriptor(uri, "r")
            ?: throw IOException("无法打开 PDF 文件")
        val outputDocument = PdfDocument()
        try {
            descriptor.use { file ->
                PdfRenderer(file).use { renderer ->
                    selectedPages.forEach { pageIndex ->
                        if (cancellationSignal.isCanceled) return false
                        renderer.openPage(pageIndex).use { sourcePage ->
                            val width = sourcePage.width.coerceAtLeast(1)
                            val height = sourcePage.height.coerceAtLeast(1)
                            val scale = renderScale(width, height)
                            val bitmap = Bitmap.createBitmap(
                                (width * scale).roundToInt().coerceAtLeast(1),
                                (height * scale).roundToInt().coerceAtLeast(1),
                                Bitmap.Config.ARGB_8888,
                            )
                            try {
                                val matrix = Matrix().apply { setScale(scale, scale) }
                                sourcePage.render(
                                    bitmap,
                                    null,
                                    matrix,
                                    PdfRenderer.Page.RENDER_MODE_FOR_PRINT,
                                )
                                val info = PdfDocument.PageInfo.Builder(
                                    width,
                                    height,
                                    pageIndex,
                                ).create()
                                val outputPage = outputDocument.startPage(info)
                                outputPage.canvas.drawBitmap(
                                    bitmap,
                                    0f,
                                    0f,
                                    Paint(Paint.FILTER_BITMAP_FLAG),
                                )
                                outputDocument.finishPage(outputPage)
                            } finally {
                                bitmap.recycle()
                            }
                        }
                    }
                }
            }

            if (cancellationSignal.isCanceled) return false
            ParcelFileDescriptor.AutoCloseOutputStream(destination).use { output ->
                outputDocument.writeTo(output)
                output.flush()
            }
            return !cancellationSignal.isCanceled
        } finally {
            outputDocument.close()
        }
    }

    private fun writeImageAsPdf(
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal,
    ): Boolean {
        val bitmap = decodeImage()
        val outputDocument = PdfDocument()
        try {
            if (cancellationSignal.isCanceled) return false
            val mediaSize = attributes?.mediaSize ?: PrintAttributes.MediaSize.ISO_A4
            val pageWidth = (mediaSize.widthMils * 72f / 1000f).roundToInt().coerceAtLeast(1)
            val pageHeight = (mediaSize.heightMils * 72f / 1000f).roundToInt().coerceAtLeast(1)
            val info = PdfDocument.PageInfo.Builder(pageWidth, pageHeight, 0).create()
            val page = outputDocument.startPage(info)
            page.canvas.drawColor(Color.WHITE)

            val margin = 18f
            val content = RectF(
                margin,
                margin,
                (pageWidth - margin).coerceAtLeast(margin + 1f),
                (pageHeight - margin).coerceAtLeast(margin + 1f),
            )
            val scale = min(
                content.width() / bitmap.width.toFloat(),
                content.height() / bitmap.height.toFloat(),
            )
            val drawWidth = bitmap.width * scale
            val drawHeight = bitmap.height * scale
            val left = content.centerX() - drawWidth / 2f
            val top = content.centerY() - drawHeight / 2f
            page.canvas.drawBitmap(
                bitmap,
                null,
                RectF(left, top, left + drawWidth, top + drawHeight),
                Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG),
            )
            outputDocument.finishPage(page)

            if (cancellationSignal.isCanceled) return false
            ParcelFileDescriptor.AutoCloseOutputStream(destination).use { output ->
                outputDocument.writeTo(output)
                output.flush()
            }
            return !cancellationSignal.isCanceled
        } finally {
            bitmap.recycle()
            outputDocument.close()
        }
    }

    private fun decodeImage(): Bitmap {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        resolver.openInputStream(uri).use { stream ->
            requireNotNull(stream) { "无法读取图片文件" }
            BitmapFactory.decodeStream(stream, null, bounds)
        }
        require(bounds.outWidth > 0 && bounds.outHeight > 0) { "图片格式无效" }

        var sampleSize = 1
        while (
            bounds.outWidth / sampleSize > MAX_IMAGE_DIMENSION ||
            bounds.outHeight / sampleSize > MAX_IMAGE_DIMENSION ||
            (bounds.outWidth / sampleSize.toLong()) *
                (bounds.outHeight / sampleSize.toLong()) > MAX_IMAGE_PIXELS
        ) {
            sampleSize *= 2
        }

        val options = BitmapFactory.Options().apply {
            inSampleSize = sampleSize
            inPreferredConfig = Bitmap.Config.ARGB_8888
        }
        return resolver.openInputStream(uri).use { stream ->
            requireNotNull(stream) { "无法读取图片文件" }
            BitmapFactory.decodeStream(stream, null, options)
        } ?: throw IOException("无法解码图片文件")
    }

    private fun renderScale(width: Int, height: Int): Float {
        val maxDimensionScale = MAX_RENDER_DIMENSION.toFloat() / max(width, height)
        val pixelCount = width.toDouble() * height.toDouble()
        val maxPixelScale = sqrt(MAX_RENDER_PIXELS / pixelCount).toFloat()
        return min(4f, min(maxDimensionScale, maxPixelScale)).coerceAtLeast(0.1f)
    }

    private fun selectPages(ranges: Array<PageRange>, totalPages: Int): List<Int> {
        if (totalPages <= 0) return emptyList()
        return ranges.asSequence()
            .flatMap { range ->
                val start = range.start.coerceAtLeast(0)
                val end = range.end.coerceAtMost(totalPages - 1)
                if (start <= end) (start..end).asSequence() else emptySequence()
            }
            .distinct()
            .sorted()
            .toList()
    }

    private companion object {
        const val MAX_IMAGE_DIMENSION = 3000
        const val MAX_IMAGE_PIXELS = 9_000_000L
        const val MAX_RENDER_DIMENSION = 4000
        const val MAX_RENDER_PIXELS = 12_000_000.0
    }
}
