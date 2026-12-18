package id.statforge.engine.api

abstract class LoaderGatewayStub : EngineGateway {
    override fun engineInfo(): String = "{}"
    override fun listMethods(): String = "{}"
    override fun listSampleDatasets(): String = "[]"
    override fun newSession(): EngineSession = LoaderSessionStub
}

class ValidLoaderGateway : LoaderGatewayStub()

class NoDefaultConstructorLoaderGateway(val unused: String) : LoaderGatewayStub()

class ThrowingLoaderGateway : LoaderGatewayStub() {
    init {
        error("loader constructor failure")
    }
}

class WrongLoaderGateway

private object LoaderSessionStub : EngineSession {
    override fun datasetOpen(path: String, format: String, optionsJson: String): String = "{}"
    override fun loadSampleDataset(sampleId: String): String = "{}"
    override fun datasetRows(
        datasetId: String,
        offset: Long,
        limit: Int,
        cols: IntArray,
    ): String = "{}"

    override fun datasetColumnProfile(datasetId: String, col: Int): String = "{}"
    override fun datasetApply(datasetId: String, opJson: String): String = "{}"
    override fun datasetUndo(datasetId: String): String = "{}"
    override fun datasetRedo(datasetId: String): String = "{}"
    override fun datasetSave(datasetId: String, path: String, format: String): String = "{}"
    override fun validateRequest(requestJson: String): String = "{}"
    override fun runMethod(requestJson: String): EngineJob = LoaderJobStub
    override fun runScript(language: String, source: String, datasetId: String?): EngineJob = LoaderJobStub
    override fun modelImport(path: String, format: String): String = "{}"
    override fun projectSave(path: String, projectJson: String): String = "{}"
    override fun projectOpen(path: String): String = "{}"
    override fun exportTable(tableJson: String, format: String): String = "{}"
    override fun close() = Unit
}

private object LoaderJobStub : EngineJob {
    override fun poll(): String = "{}"
    override fun cancel() = Unit
    override fun close() = Unit
}
