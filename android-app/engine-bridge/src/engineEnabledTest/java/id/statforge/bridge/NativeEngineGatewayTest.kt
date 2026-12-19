package id.statforge.bridge

import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGatewayLoader
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class NativeEngineGatewayTest {
    @Test
    fun publicNoArgumentConstructorIsAvailableToTheLoader() {
        assertNotNull(NativeEngineGateway::class.java.getConstructor())
    }

    @Test
    fun loaderFindsTheNoArgumentGatewayWithoutCallingNativeCode() {
        assertTrue(EngineGatewayLoader.load() is NativeEngineGateway)
    }

    @Test
    fun forwardsTopLevelEngineCatalogCalls() {
        val gateway = NativeEngineGateway(FakeBindings(RecordingSession()))

        assertEquals("engine-info", gateway.engineInfo())
        assertEquals("methods", gateway.listMethods())
        assertEquals("samples", gateway.listSampleDatasets())
    }

    @Test
    fun mapsUnsignedRowsAndNullScriptDatasetToTheRustSurface() {
        val nativeSession = RecordingSession()
        val session = NativeEngineGateway(FakeBindings(nativeSession)).newSession()

        assertEquals("rows", session.datasetRows("ds-1", 12L, 30, intArrayOf(0, 2)))
        assertEquals(12UL, nativeSession.offset)
        assertEquals(30U, nativeSession.limit)
        assertEquals(listOf(0U, 2U), nativeSession.columns)

        session.runScript("stata", "display 1", null).close()
        assertEquals("", nativeSession.scriptDatasetId)
        session.close()
    }

    @Test
    fun forwardsJobPollingCancellationAndClose() {
        val nativeSession = RecordingSession()
        val job = NativeEngineGateway(FakeBindings(nativeSession)).newSession().runMethod("{}")

        assertEquals("job", job.poll())
        job.cancel()
        job.close()

        assertTrue(nativeSession.lastJob.cancelled)
        assertTrue(nativeSession.lastJob.closed)
    }

    @Test
    fun wrapsBridgeErrorJsonWithoutChangingItsPayload() {
        val session = NativeEngineGateway(FakeBindings(FailingSession())).newSession()
        val exception = assertThrows(EngineException::class.java) {
            session.datasetOpen("input.csv", "csv", "{}")
        }

        assertEquals(ERROR_JSON, exception.errorJson)
    }

    @Test
    fun rejectsNegativeUnsignedArgumentsBeforeCallingRust() {
        val nativeSession = RecordingSession()
        val session = NativeEngineGateway(FakeBindings(nativeSession)).newSession()

        assertThrows(IllegalArgumentException::class.java) {
            session.datasetRows("ds-1", -1L, 1, intArrayOf(0))
        }
        assertThrows(IllegalArgumentException::class.java) {
            session.datasetColumnProfile("ds-1", -1)
        }
        assertNull(nativeSession.offset)
        assertNull(nativeSession.columns)
    }

    private class FakeBindings(private val session: NativeSessionBindings) : NativeBindings {
        override fun engineInfo(): String = "engine-info"
        override fun listMethods(): String = "methods"
        override fun listSampleDatasets(): String = "samples"
        override fun newSession(): NativeSessionBindings = session
    }

    private open class RecordingSession : NativeSessionBindings {
        var offset: ULong? = null
        var limit: UInt? = null
        var columns: List<UInt>? = null
        var scriptDatasetId: String? = null
        val lastJob = RecordingJob()

        override fun datasetOpen(path: String, format: String, optionsJson: String): String = "opened"

        override fun loadSampleDataset(sampleId: String): String = "loaded"

        override fun datasetRows(
            datasetId: String,
            offset: ULong,
            limit: UInt,
            cols: List<UInt>,
        ): String {
            this.offset = offset
            this.limit = limit
            columns = cols
            return "rows"
        }

        override fun datasetColumnProfile(datasetId: String, col: UInt): String = "profile"

        override fun datasetApply(datasetId: String, opJson: String): String = "applied"

        override fun datasetUndo(datasetId: String): String = "undone"

        override fun datasetRedo(datasetId: String): String = "redone"

        override fun datasetSave(datasetId: String, path: String, format: String): String = "saved"

        override fun validateRequest(requestJson: String): String = "valid"

        override fun runMethod(requestJson: String): NativeJobBindings = lastJob

        override fun runScript(
            language: String,
            source: String,
            datasetIdOrEmpty: String,
        ): NativeJobBindings {
            scriptDatasetId = datasetIdOrEmpty
            return lastJob
        }

        override fun modelImport(path: String, format: String): String = "imported"

        override fun projectSave(path: String, projectJson: String): String = "saved"

        override fun projectOpen(path: String): String = "opened"

        override fun exportTable(tableJson: String, format: String): String = "exported"

        override fun close() = Unit
    }

    private class FailingSession : RecordingSession() {
        override fun datasetOpen(path: String, format: String, optionsJson: String): String {
            throw BridgeError.ErrorJson(ERROR_JSON)
        }
    }

    private class RecordingJob : NativeJobBindings {
        var cancelled = false
        var closed = false

        override fun poll(): String = "job"
        override fun cancel() {
            cancelled = true
        }
        override fun close() {
            closed = true
        }
    }

    private companion object {
        const val ERROR_JSON =
            "{\"code\":\"E_INVALID_REQUEST\",\"message_id\":\"Permintaan tidak valid.\"," +
                "\"message_en\":\"Invalid request.\",\"suggested_actions\":[],\"details\":{}," +
                "\"technical\":\"bad input\"}"
    }
}
