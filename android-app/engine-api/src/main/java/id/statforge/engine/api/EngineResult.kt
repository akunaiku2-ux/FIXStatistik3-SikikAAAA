package id.statforge.engine.api

import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.descriptors.PolymorphicKind
import kotlinx.serialization.descriptors.PrimitiveKind
import kotlinx.serialization.descriptors.PrimitiveSerialDescriptor
import kotlinx.serialization.descriptors.SerialDescriptor
import kotlinx.serialization.descriptors.buildSerialDescriptor
import kotlinx.serialization.encoding.Decoder
import kotlinx.serialization.encoding.Encoder
import kotlinx.serialization.json.JsonDecoder
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonEncoder
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject

/** Typed A.7.3 result envelope with forward-compatible blocks and references. */
@Serializable
data class EngineResult(
    val contract: String,
    @SerialName("method_id") val methodId: String,
    val profile: String,
    val seed: ULong,
    @SerialName("engine_version") val engineVersion: String,
    @SerialName("options_effective") val optionsEffective: JsonObject,
    val warnings: List<ResultWarning> = emptyList(),
    val blocks: List<ResultBlock> = emptyList(),
    val references: List<Reference> = emptyList(),
)

/** One result block; unknown future types are retained as [GenericBlock]. */
@Serializable(with = ResultBlockSerializer::class)
sealed interface ResultBlock {
    val type: String
    val id: String
}

/** Table result block. */
@Serializable
data class TableBlock(
    override val id: String,
    val title: String,
    val columns: List<TableColumn> = emptyList(),
    val rows: List<List<JsonElement>> = emptyList(),
    val notes: List<String> = emptyList(),
    override val type: String = "table",
) : ResultBlock

/** One table column and its presentation format. */
@Serializable
data class TableColumn(
    val key: String,
    val label: String,
    val align: String,
    val format: String,
    val decimals: Int? = null,
)

/** Chart result block with additive chart-kind fallback. */
@Serializable
data class ChartBlock(
    override val id: String,
    val title: String,
    @SerialName("chart_kind") val chartKind: ChartKind,
    @SerialName("x_axis") val xAxis: ChartAxis,
    @SerialName("y_axis") val yAxis: ChartAxis,
    val series: List<ChartSeries> = emptyList(),
    val annotations: List<JsonElement> = emptyList(),
    override val type: String = "chart",
) : ResultBlock

/** Chart axis metadata; unspecified bounds remain null. */
@Serializable
data class ChartAxis(
    val label: String,
    val min: Double? = null,
    val max: Double? = null,
)

/** One chart series; JSON numbers and nulls remain JsonElement values. */
@Serializable
data class ChartSeries(
    val name: String,
    val kind: String,
    val x: List<JsonElement> = emptyList(),
    val y: List<JsonElement> = emptyList(),
    val lo: List<JsonElement> = emptyList(),
    val hi: List<JsonElement> = emptyList(),
)

/** Chart kinds frozen by A.7.3 plus a fallback for additive future kinds. */
@Serializable(with = ChartKindSerializer::class)
enum class ChartKind(val wireName: String) {
    EVENT_STUDY("event_study"),
    QQ("qq"),
    SCREE("scree"),
    ROC("roc"),
    KM("km"),
    IRF("irf"),
    FEVD("fevd"),
    VOLATILITY("volatility"),
    CUSUM("cusum"),
    CUSUMSQ("cusumsq"),
    IPMA("ipma"),
    RESIDUALS("residuals"),
    MARGINS("margins"),
    RDD("rdd"),
    FORECAST("forecast"),
    DENDROGRAM("dendrogram"),
    FOREST("forest"),
    FUNNEL("funnel"),
    MAP("map"),
    GENERIC("generic");

    companion object {
        /** Returns the matching wire kind or [GENERIC] for an additive unknown value. */
        fun fromWire(value: String): ChartKind = entries.firstOrNull {
            it.wireName == value
        } ?: GENERIC
    }
}

/** String serializer that maps an unknown chart kind to [ChartKind.GENERIC]. */
object ChartKindSerializer : KSerializer<ChartKind> {
    override val descriptor: SerialDescriptor = PrimitiveSerialDescriptor(
        "id.statforge.engine.api.ChartKind",
        PrimitiveKind.STRING,
    )

    override fun deserialize(decoder: Decoder): ChartKind = ChartKind.fromWire(decoder.decodeString())

    override fun serialize(encoder: Encoder, value: ChartKind) {
        encoder.encodeString(value.wireName)
    }
}

/** Markdown text result block. */
@Serializable
data class TextBlock(
    override val id: String,
    val markdown: String,
    override val type: String = "text",
) : ResultBlock

/** Open SEM result maps whose statistic names are additive. */
@Serializable
data class ModelResultBlock(
    override val id: String,
    @SerialName("node_stats") val nodeStats: Map<String, JsonObject> = emptyMap(),
    @SerialName("edge_stats") val edgeStats: Map<String, JsonObject> = emptyMap(),
    val flags: Map<String, JsonElement> = emptyMap(),
    override val type: String = "model_result",
) : ResultBlock

/** Unmodified future block so a newer engine does not break an older APP consumer. */
data class GenericBlock(val raw: JsonObject) : ResultBlock {
    override val type: String
        get() = raw.stringValue("type") ?: "generic"

    override val id: String
        get() = raw.stringValue("id") ?: ""
}

/** Content-based result-block serializer using the contract's `type` discriminator. */
object ResultBlockSerializer : KSerializer<ResultBlock> {
    override val descriptor: SerialDescriptor = buildSerialDescriptor(
        "id.statforge.engine.api.ResultBlock",
        PolymorphicKind.SEALED,
    )

    override fun deserialize(decoder: Decoder): ResultBlock {
        val jsonDecoder = decoder as? JsonDecoder
            ?: throw SerializationException("ResultBlock requires a JSON decoder")
        val content = jsonDecoder.decodeJsonElement().jsonObject
        return when (content.stringValue("type")) {
            "table" -> jsonDecoder.json.decodeFromJsonElement(TableBlock.serializer(), content)
            "chart" -> jsonDecoder.json.decodeFromJsonElement(ChartBlock.serializer(), content)
            "text" -> jsonDecoder.json.decodeFromJsonElement(TextBlock.serializer(), content)
            "model_result" -> jsonDecoder.json.decodeFromJsonElement(
                ModelResultBlock.serializer(),
                content,
            )
            else -> GenericBlock(content)
        }
    }

    override fun serialize(encoder: Encoder, value: ResultBlock) {
        val jsonEncoder = encoder as? JsonEncoder
            ?: throw SerializationException("ResultBlock requires a JSON encoder")
        val content = when (value) {
            is TableBlock -> jsonEncoder.json.encodeToJsonElement(TableBlock.serializer(), value)
            is ChartBlock -> jsonEncoder.json.encodeToJsonElement(ChartBlock.serializer(), value)
            is TextBlock -> jsonEncoder.json.encodeToJsonElement(TextBlock.serializer(), value)
            is ModelResultBlock -> jsonEncoder.json.encodeToJsonElement(
                ModelResultBlock.serializer(),
                value,
            )
            is GenericBlock -> value.raw
        }
        jsonEncoder.encodeJsonElement(content)
    }
}

private fun JsonObject.stringValue(key: String): String? = (this[key] as? JsonPrimitive)?.content
