package id.statforge.engine.api

/** Synchronous entry point implemented by the optional native engine bridge. */
interface EngineGateway {
    fun engineInfo(): String
    fun listMethods(): String
    fun listSampleDatasets(): String
    fun newSession(): EngineSession
}

/** A synchronous dataset and analysis session; callers must use a background dispatcher. */
interface EngineSession : AutoCloseable {
    fun datasetOpen(path: String, format: String, optionsJson: String): String
    fun loadSampleDataset(sampleId: String): String
    fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String
    fun datasetColumnProfile(datasetId: String, col: Int): String
    fun datasetApply(datasetId: String, opJson: String): String
    fun datasetUndo(datasetId: String): String
    fun datasetRedo(datasetId: String): String
    fun datasetSave(datasetId: String, path: String, format: String): String
    fun validateRequest(requestJson: String): String
    fun runMethod(requestJson: String): EngineJob
    fun runScript(language: String, source: String, datasetId: String?): EngineJob
    fun modelImport(path: String, format: String): String
    fun projectSave(path: String, projectJson: String): String
    fun projectOpen(path: String): String
    fun exportTable(tableJson: String, format: String): String
}

/** A synchronous native job whose state is polled on a background dispatcher. */
interface EngineJob : AutoCloseable {
    fun poll(): String
    fun cancel()
}

/**
 * Carries the structured bridge error required by A.7.2.
 *
 * The raw JSON is retained for diagnostics and [EngineErrorMapper]. UI code must map it to
 * [HumanError] instead of displaying [message] or the raw `technical` field.
 */
class EngineException(val errorJson: String) : Exception(errorJson)
