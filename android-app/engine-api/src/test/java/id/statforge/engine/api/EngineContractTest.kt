package id.statforge.engine.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineContractTest {
    @Test
    fun gatewayExposesFrozenMethods() {
        val methods = EngineGateway::class.java.declaredMethods.associateBy { it.name }

        assertEquals(
            setOf("engineInfo", "listMethods", "listSampleDatasets", "newSession"),
            methods.keys,
        )
        assertEquals(String::class.java, methods.getValue("engineInfo").returnType)
        assertEquals(String::class.java, methods.getValue("listMethods").returnType)
        assertEquals(String::class.java, methods.getValue("listSampleDatasets").returnType)
        assertEquals(EngineSession::class.java, methods.getValue("newSession").returnType)
    }

    @Test
    fun sessionExposesFrozenSignatures() {
        val methods = EngineSession::class.java.declaredMethods.associateBy { it.name }
        val string = String::class.java
        val long = java.lang.Long.TYPE
        val int = java.lang.Integer.TYPE
        val expectedParameters = mapOf(
            "datasetOpen" to listOf(string, string, string),
            "loadSampleDataset" to listOf(string),
            "datasetRows" to listOf(string, long, int, IntArray::class.java),
            "datasetColumnProfile" to listOf(string, int),
            "datasetApply" to listOf(string, string),
            "datasetUndo" to listOf(string),
            "datasetRedo" to listOf(string),
            "datasetSave" to listOf(string, string, string),
            "validateRequest" to listOf(string),
            "runMethod" to listOf(string),
            "runScript" to listOf(string, string, string),
            "modelImport" to listOf(string, string),
            "projectSave" to listOf(string, string),
            "projectOpen" to listOf(string),
            "exportTable" to listOf(string, string),
        )

        assertEquals(expectedParameters.keys, methods.keys)
        expectedParameters.forEach { (name, parameters) ->
            assertEquals(name, parameters, methods.getValue(name).parameterTypes.toList())
        }
        assertEquals(EngineJob::class.java, methods.getValue("runMethod").returnType)
        assertEquals(EngineJob::class.java, methods.getValue("runScript").returnType)
        assertTrue(AutoCloseable::class.java.isAssignableFrom(EngineSession::class.java))
    }

    @Test
    fun jobExposesPollCancelAndClose() {
        val methods = EngineJob::class.java.declaredMethods.associateBy { it.name }

        assertEquals(setOf("poll", "cancel"), methods.keys)
        assertEquals(String::class.java, methods.getValue("poll").returnType)
        assertEquals(Void.TYPE, methods.getValue("cancel").returnType)
        assertEquals(Void.TYPE, EngineJob::class.java.getMethod("close").returnType)
        assertTrue(AutoCloseable::class.java.isAssignableFrom(EngineJob::class.java))
    }

    @Test
    fun exceptionRetainsStructuredJsonForTheMapper() {
        val exception = EngineException("{\"code\":\"E_INTERNAL\"}")

        assertEquals("{\"code\":\"E_INTERNAL\"}", exception.errorJson)
        assertEquals(exception.errorJson, exception.message)
    }
}
