package dev.mouya.lenovoprinter

internal class NativePrinter private constructor() {
    companion object {
        @JvmStatic
        external fun nativeBuildExperimentalJob(
            paperIndex: Int,
            resolutionIndex: Int,
            mediaIndex: Int,
            copies: Int,
            tonerSave: Boolean,
            rowBytes: Int,
            rows: ByteArray,
        ): ByteArray

        @JvmStatic
        external fun nativeHalftoneGray8(
            width: Int,
            height: Int,
            inputStride: Int,
            gray: ByteArray,
            tileWidth: Int,
            tileHeight: Int,
            thresholds: ByteArray,
            outputAlignment: Int,
        ): ByteArray

        init {
            System.loadLibrary("lenovo_printer_android")
        }
    }
}
