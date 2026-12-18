package id.statforge.engine.api

import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineJsonTest {
    @Test
    fun engineInfoIgnoresFutureFields() {
        val info = EngineJson.parse<EngineInfo>(fixture("engine-info.json"))

        assertEquals("0.1.0-test", info.engineVersion)
        assertEquals("1.0", info.contractVersion)
        assertEquals(listOf("general.descriptives.summary"), info.methodsImplemented)
        assertEquals(listOf("general.reg.ols"), info.methodsPlanned)
    }

    @Test
    fun methodCatalogParsesTypedNestedModels() {
        val catalog = EngineJson.parse<MethodCatalog>(fixture("method-catalog.json"))

        val method = catalog.methods.single()
        assertEquals("general.descriptives.summary", method.id)
        assertEquals("implemented", method.status)
        assertEquals(listOf("scale", "ordinal"), method.slots.single().accepts.measures)
        val option = method.options.single()
        assertEquals("listwise", option.default.jsonPrimitive.content)
        assertEquals("pairwise", option.defaultByProfile.getValue("spss").jsonPrimitive.content)
        assertEquals(listOf("listwise", "pairwise"), option.choices)
        assertEquals("ref-1", method.references.single().id)
    }

    @Test
    fun datasetAndRowsPreserveTypedValuesAndNulls() {
        val dataset = EngineJson.parse<DatasetInfo>(fixture("dataset-info.json"))
        val rows = EngineJson.parse<RowsWindow>(fixture("rows-window.json"))

        assertEquals(2L, dataset.nRows)
        assertEquals(7L, dataset.revision)
        assertEquals(listOf("group"), dataset.splitCols)
        assertEquals(JsonNull, dataset.columns.single().userMissing[1])
        assertEquals(4, rows.rowCount)
        assertEquals(2L, rows.offset)
        assertEquals(JsonNull, rows.columns.single().values[1])
        assertEquals("raw", rows.columns.single().values[2].jsonPrimitive.content)
        assertEquals(listOf(false, true, false, false), rows.columns.single().userMissingFlags)
    }

    @Test
    fun requestAcceptsMaximumUnsignedSeedAndFutureFields() {
        val request = EngineJson.parse<EngineRequest>(fixture("engine-request.json"))

        assertEquals(ULong.MAX_VALUE, request.seed)
        assertEquals(listOf("age"), request.roles.getValue("variables"))
        assertEquals("listwise", request.options.getValue("missing").jsonPrimitive.content)
        assertTrue(request.model!!.containsKey("future_model"))
        assertTrue(request.spatial!!.containsKey("future_spatial"))
    }

    @Test
    fun validationReportParsesActionPayload() {
        val report = EngineJson.parse<ValidationReport>(fixture("validation-report.json"))

        assertEquals(false, report.ok)
        val issue = report.issues.single()
        assertEquals("E_TYPE_MISMATCH", issue.code)
        val fix = requireNotNull(issue.fix)
        assertEquals("make_dummies", fix.actionId)
        assertEquals("age", fix.payload.getValue("column").jsonPrimitive.content)
    }

    @Test
    fun resultFallsBackForFutureChartAndBlock() {
        val result = EngineJson.parse<EngineResult>(fixture("engine-result.json"))

        assertEquals(42UL, result.seed)
        assertEquals(5, result.blocks.size)
        assertTrue(result.blocks[1] is ChartBlock)
        val chart = result.blocks[1] as ChartBlock
        assertEquals(ChartKind.GENERIC, chart.chartKind)
        assertEquals(10.0, chart.xAxis.max!!, 0.0)
        assertTrue(result.blocks[4] is GenericBlock)
        val generic = result.blocks[4] as GenericBlock
        assertEquals("hologram", generic.type)
        assertEquals("future-block", generic.id)
        assertEquals(1, generic.raw.getValue("payload").jsonObject.getValue("x").jsonPrimitive.content.toInt())
    }

    @Test
    fun knownBlocksRemainTyped() {
        val result = EngineJson.parse<EngineResult>(fixture("engine-result.json"))

        assertTrue(result.blocks[0] is TableBlock)
        assertTrue(result.blocks[2] is TextBlock)
        assertTrue(result.blocks[3] is ModelResultBlock)
        val table = result.blocks[0] as TableBlock
        assertEquals(2, table.columns.single().decimals!!)
        assertEquals(JsonNull, table.rows[0][1])
        val model = result.blocks[3] as ModelResultBlock
        assertTrue(model.nodeStats.getValue("construct").containsKey("r2"))
    }

    @Test
    fun resultRoundTripRetainsKnownAndGenericDiscriminators() {
        val original = EngineJson.parse<EngineResult>(fixture("engine-result.json"))

        val encoded = EngineJson.format.encodeToString(EngineResult.serializer(), original)
        val decoded = EngineJson.parse<EngineResult>(encoded)

        assertTrue(decoded.blocks[0] is TableBlock)
        assertEquals("table", decoded.blocks[0].type)
        assertTrue(decoded.blocks[4] is GenericBlock)
        assertEquals("hologram", decoded.blocks[4].type)
    }

    @Test
    fun wrongKnownTypeIsNotCoerced() {
        val malformed = fixture("dataset-info.json").replace("\"n_rows\": 2", "\"n_rows\": \"many\"")

        assertThrows(SerializationException::class.java) {
            EngineJson.parse<DatasetInfo>(malformed)
        }
    }

    private fun fixture(name: String): String {
        val resource = requireNotNull(javaClass.getResource("/fixtures/$name")) {
            "Missing fixture $name"
        }
        return resource.readText()
    }
}
