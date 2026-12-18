package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

/** Engine identity and the method IDs reported by the native runtime. */
@Serializable
data class EngineInfo(
    @SerialName("engine_version") val engineVersion: String,
    @SerialName("contract_version") val contractVersion: String,
    @SerialName("git_sha") val gitSha: String,
    @SerialName("methods_implemented") val methodsImplemented: List<String>,
    @SerialName("methods_planned") val methodsPlanned: List<String>,
)

/** Typed A.7.3 request envelope; open option/model/spatial payloads remain additive. */
@Serializable
data class EngineRequest(
    val contract: String,
    @SerialName("method_id") val methodId: String,
    @SerialName("dataset_id") val datasetId: String,
    val profile: String,
    val roles: Map<String, List<String>>,
    val options: JsonObject,
    val seed: ULong,
    val model: JsonObject? = null,
    val spatial: JsonObject? = null,
)

/** Dataset metadata returned by the engine. */
@Serializable
data class DatasetInfo(
    @SerialName("dataset_id") val datasetId: String,
    val name: String,
    @SerialName("n_rows") val nRows: Long,
    @SerialName("n_cols") val nCols: Int,
    val revision: Long,
    @SerialName("can_undo") val canUndo: Boolean,
    @SerialName("can_redo") val canRedo: Boolean,
    @SerialName("filter_active") val filterActive: Boolean,
    val columns: List<DatasetColumn>,
    @SerialName("weight_col") val weightCol: String? = null,
    @SerialName("split_cols") val splitCols: List<String> = emptyList(),
)

/** One dataset column, including additive dtype/measure identifiers as strings. */
@Serializable
data class DatasetColumn(
    val index: Int,
    val name: String,
    val label: String,
    val dtype: String,
    val measure: String,
    @SerialName("n_missing") val nMissing: Long,
    @SerialName("value_labels") val valueLabels: Map<String, String> = emptyMap(),
    @SerialName("user_missing") val userMissing: List<JsonElement> = emptyList(),
)

/** One page of dataset rows. */
@Serializable
data class RowsWindow(
    @SerialName("dataset_id") val datasetId: String,
    val revision: Long,
    val offset: Long,
    @SerialName("row_count") val rowCount: Int,
    val columns: List<RowsColumn>,
)

/** Column values in a row window; `JsonNull` represents a system-missing cell. */
@Serializable
data class RowsColumn(
    val index: Int,
    val name: String,
    val values: List<JsonElement>,
    @SerialName("user_missing_flags") val userMissingFlags: List<Boolean> = emptyList(),
)

/** Result of Smart Variable Type Guard validation. */
@Serializable
data class ValidationReport(
    val ok: Boolean,
    val issues: List<ValidationIssue>,
)

/** One localized validation issue and its optional corrective action. */
@Serializable
data class ValidationIssue(
    val severity: String,
    val slot: String,
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
    val column: String? = null,
    val fix: SuggestedAction? = null,
)

/** A localized action that can be offered by the UI. */
@Serializable
data class SuggestedAction(
    @SerialName("action_id") val actionId: String,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
    val payload: JsonObject = JsonObject(emptyMap()),
)

/** A method or result reference with optional additive identifiers and links. */
@Serializable
data class Reference(
    val id: String,
    @SerialName("citation_text") val citationText: String,
    val verified: Boolean,
    val doi: String? = null,
    val url: String? = null,
    @SerialName("why_id") val whyId: String? = null,
    @SerialName("why_en") val whyEn: String? = null,
)

/** A localized non-fatal result warning. */
@Serializable
data class ResultWarning(
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
)
