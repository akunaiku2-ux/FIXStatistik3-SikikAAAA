package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject

/** Structured A.7.6 error received from the engine. */
@Serializable
data class EngineError(
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
    @SerialName("suggested_actions") val suggestedActions: List<SuggestedAction> = emptyList(),
    val details: JsonObject = JsonObject(emptyMap()),
    val technical: String? = null,
)

/** UI-safe error that deliberately contains neither `details` nor `technical`. */
data class HumanError(
    val code: String,
    val messageId: String,
    val messageEn: String,
    val suggestedActions: List<HumanAction>,
)

/** UI-safe corrective action. */
data class HumanAction(
    val actionId: String,
    val labelId: String,
    val labelEn: String,
    val payload: JsonObject,
)

/** Converts bridge errors to localized UI models without exposing diagnostic payloads. */
object EngineErrorMapper {
    private val fallback = HumanError(
        code = "E_INTERNAL",
        messageId = "Mesin statistik tidak dapat menyelesaikan permintaan.",
        messageEn = "The statistics engine could not complete the request.",
        suggestedActions = emptyList(),
    )

    /** Maps valid errors and uses a non-sensitive fallback for malformed input. */
    fun fromJson(errorJson: String): HumanError {
        val error = try {
            EngineJson.parse<EngineError>(errorJson)
        } catch (_: SerializationException) {
            return fallback
        }
        if (error.code.isBlank() || error.messageId.isBlank() || error.messageEn.isBlank()) {
            return fallback
        }
        return HumanError(
            code = error.code,
            messageId = error.messageId,
            messageEn = error.messageEn,
            suggestedActions = error.suggestedActions
                .filter {
                    it.actionId.isNotBlank() && it.labelId.isNotBlank() && it.labelEn.isNotBlank()
                }
                .map {
                    HumanAction(
                        actionId = it.actionId,
                        labelId = it.labelId,
                        labelEn = it.labelEn,
                        payload = it.payload,
                    )
                },
        )
    }

    /** Maps an [EngineException] through its structured property, never through raw UI text. */
    fun fromException(exception: EngineException): HumanError = fromJson(exception.errorJson)
}
