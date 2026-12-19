package id.statforge.bridge

import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/** Test seam around UniFFI's generated entry points and object wrappers. */
internal interface NativeBindings {
    fun engineInfo(): String
    fun listMethods(): String
    fun listSampleDatasets(): String
    fun newSession(): NativeSessionBindings
}

/** UniFFI-compatible session methods, kept separate from generated wrapper classes. */
internal interface NativeSessionBindings : AutoCloseable {
    fun datasetOpen(path: String, format: String, optionsJson: String): String
    fun loadSampleDataset(sampleId: String): String
    fun datasetRows(datasetId: String, offset: ULong, limit: UInt, cols: List<UInt>): String
    fun datasetColumnProfile(datasetId: String, col: UInt): String
    fun datasetApply(datasetId: String, opJson: String): String
    fun datasetUndo(datasetId: String): String
    fun datasetRedo(datasetId: String): String
    fun datasetSave(datasetId: String, path: String, format: String): String
    fun validateRequest(requestJson: String): String
    fun runMethod(requestJson: String): NativeJobBindings
    fun runScript(language: String, source: String, datasetIdOrEmpty: String): NativeJobBindings
    fun modelImport(path: String, format: String): String
    fun projectSave(path: String, projectJson: String): String
    fun projectOpen(path: String): String
    fun exportTable(tableJson: String, format: String): String
}

/** UniFFI-compatible job methods. */
internal interface NativeJobBindings : AutoCloseable {
    fun poll(): String
    fun cancel()
}

private object UniFFINativeBindings : NativeBindings {
    override fun engineInfo(): String = id.statforge.bridge.engineInfo()

    override fun listMethods(): String = id.statforge.bridge.listMethods()

    override fun listSampleDatasets(): String = id.statforge.bridge.listSampleDatasets()

    override fun newSession(): NativeSessionBindings =
        UniFFINativeSession(id.statforge.bridge.newSession())
}

private class UniFFINativeSession(
    private val session: Session,
) : NativeSessionBindings {
    override fun datasetOpen(path: String, format: String, optionsJson: String): String =
        session.datasetOpen(path, format, optionsJson)

    override fun loadSampleDataset(sampleId: String): String = session.loadSampleDataset(sampleId)

    override fun datasetRows(
        datasetId: String,
        offset: ULong,
        limit: UInt,
        cols: List<UInt>,
    ): String = session.datasetRows(datasetId, offset, limit, cols)

    override fun datasetColumnProfile(datasetId: String, col: UInt): String =
        session.datasetColumnProfile(datasetId, col)

    override fun datasetApply(datasetId: String, opJson: String): String =
        session.datasetApply(datasetId, opJson)

    override fun datasetUndo(datasetId: String): String = session.datasetUndo(datasetId)

    override fun datasetRedo(datasetId: String): String = session.datasetRedo(datasetId)

    override fun datasetSave(datasetId: String, path: String, format: String): String =
        session.datasetSave(datasetId, path, format)

    override fun validateRequest(requestJson: String): String = session.validateRequest(requestJson)

    override fun runMethod(requestJson: String): NativeJobBindings =
        UniFFINativeJob(session.runMethod(requestJson))

    override fun runScript(
        language: String,
        source: String,
        datasetIdOrEmpty: String,
    ): NativeJobBindings = UniFFINativeJob(session.runScript(language, source, datasetIdOrEmpty))

    override fun modelImport(path: String, format: String): String =
        session.modelImport(path, format)

    override fun projectSave(path: String, projectJson: String): String =
        session.projectSave(path, projectJson)

    override fun projectOpen(path: String): String = session.projectOpen(path)

    override fun exportTable(tableJson: String, format: String): String =
        session.exportTable(tableJson, format)

    override fun close() = session.close()
}

private class UniFFINativeJob(
    private val job: Job,
) : NativeJobBindings {
    override fun poll(): String = job.poll()

    override fun cancel() = job.cancel()

    override fun close() = job.close()
}

/** Synchronous adapter from the generated UniFFI binding to the optional APP-facing API. */
class NativeEngineGateway internal constructor(
    private val bindings: NativeBindings,
) : EngineGateway {
    /** Creates the gateway required by [id.statforge.engine.api.EngineGatewayLoader]. */
    constructor() : this(UniFFINativeBindings)

    override fun engineInfo(): String = bindings.engineInfo()

    override fun listMethods(): String = bindings.listMethods()

    override fun listSampleDatasets(): String = bindings.listSampleDatasets()

    override fun newSession(): EngineSession = NativeEngineSession(bindings.newSession())
}

private class NativeEngineSession(
    private val session: NativeSessionBindings,
) : EngineSession {
    override fun datasetOpen(path: String, format: String, optionsJson: String): String =
        translateBridgeError { session.datasetOpen(path, format, optionsJson) }

    override fun loadSampleDataset(sampleId: String): String =
        translateBridgeError { session.loadSampleDataset(sampleId) }

    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
        require(offset >= 0L) { "offset must be non-negative" }
        require(limit >= 0) { "limit must be non-negative" }
        require(cols.all { it >= 0 }) { "column indexes must be non-negative" }
        return translateBridgeError {
            session.datasetRows(
                datasetId = datasetId,
                offset = offset.toULong(),
                limit = limit.toUInt(),
                cols = cols.map(Int::toUInt),
            )
        }
    }

    override fun datasetColumnProfile(datasetId: String, col: Int): String {
        require(col >= 0) { "column index must be non-negative" }
        return translateBridgeError { session.datasetColumnProfile(datasetId, col.toUInt()) }
    }

    override fun datasetApply(datasetId: String, opJson: String): String =
        translateBridgeError { session.datasetApply(datasetId, opJson) }

    override fun datasetUndo(datasetId: String): String =
        translateBridgeError { session.datasetUndo(datasetId) }

    override fun datasetRedo(datasetId: String): String =
        translateBridgeError { session.datasetRedo(datasetId) }

    override fun datasetSave(datasetId: String, path: String, format: String): String =
        translateBridgeError { session.datasetSave(datasetId, path, format) }

    override fun validateRequest(requestJson: String): String =
        translateBridgeError { session.validateRequest(requestJson) }

    override fun runMethod(requestJson: String): EngineJob =
        NativeEngineJob(translateBridgeError { session.runMethod(requestJson) })

    override fun runScript(language: String, source: String, datasetId: String?): EngineJob =
        NativeEngineJob(
            translateBridgeError { session.runScript(language, source, datasetId.orEmpty()) },
        )

    override fun modelImport(path: String, format: String): String =
        translateBridgeError { session.modelImport(path, format) }

    override fun projectSave(path: String, projectJson: String): String =
        translateBridgeError { session.projectSave(path, projectJson) }

    override fun projectOpen(path: String): String =
        translateBridgeError { session.projectOpen(path) }

    override fun exportTable(tableJson: String, format: String): String =
        translateBridgeError { session.exportTable(tableJson, format) }

    override fun close() = session.close()
}

private class NativeEngineJob(
    private val job: NativeJobBindings,
) : EngineJob {
    override fun poll(): String = job.poll()

    override fun cancel() = job.cancel()

    override fun close() = job.close()
}

private inline fun <T> translateBridgeError(block: () -> T): T {
    try {
        return block()
    } catch (error: BridgeError) {
        val errorJson = when (error) {
            is BridgeError.ErrorJson -> error.errorJson
        }
        throw EngineException(errorJson)
    }
}
