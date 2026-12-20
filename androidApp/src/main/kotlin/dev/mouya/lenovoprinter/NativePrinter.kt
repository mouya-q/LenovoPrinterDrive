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

        init {
            System.loadLibrary("lenovo_printer_android")
        }
    }
}
