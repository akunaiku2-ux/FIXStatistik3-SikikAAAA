package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

/** Method catalog returned by `listMethods`. */
@Serializable
data class MethodCatalog(
    val contract: String,
    val methods: List<MethodDefinition>,
)

/** Generic method metadata used to render catalog and option UI without hardcoded method IDs. */
@Serializable
data class MethodDefinition(
    val id: String,
    val tier: String,
    val family: String,
    val priority: String,
    @SerialName("title_id") val titleId: String,
    @SerialName("title_en") val titleEn: String,
    @SerialName("description_id") val descriptionId: String,
    @SerialName("description_en") val descriptionEn: String,
    val status: String,
    @SerialName("profiles_supported") val profilesSupported: List<String>,
    val slots: List<MethodSlot>,
    val options: List<MethodOption>,
    val references: List<Reference>,
    @SerialName("supports_canvas") val supportsCanvas: Boolean,
)

/** One variable-role slot accepted by a method. */
@Serializable
data class MethodSlot(
    val key: String,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
    val accepts: SlotAccepts,
    val min: Int,
    val max: Int,
    val required: Boolean,
)

/** Measure and dtype constraints for a method slot. */
@Serializable
data class SlotAccepts(
    val measures: List<String>,
    val dtypes: List<String>,
)

/** One typed method option; its default remains JSON because the contract allows several types. */
@Serializable
data class MethodOption(
    val key: String,
    val type: String,
    val default: JsonElement,
    val advanced: Boolean,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
    @SerialName("default_by_profile") val defaultByProfile: Map<String, JsonElement> = emptyMap(),
    val choices: List<String> = emptyList(),
    val min: Double? = null,
    val max: Double? = null,
)
