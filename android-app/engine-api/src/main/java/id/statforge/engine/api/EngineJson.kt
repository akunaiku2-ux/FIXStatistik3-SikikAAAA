package id.statforge.engine.api

import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json

/** JSON configuration shared by all A.7 contract models. */
object EngineJson {
    /**
     * Accepts additive fields while preserving strict known-type and finite-number checks.
     *
     * Optional properties have defaults in the models. Unknown result blocks are handled by
     * [ResultBlockSerializer], rather than by relaxing known property types.
     */
    val format: Json = Json {
        ignoreUnknownKeys = true
        explicitNulls = false
        encodeDefaults = true
        coerceInputValues = false
        allowSpecialFloatingPointValues = false
    }

    /** Decodes one contract model from its JSON representation. */
    inline fun <reified T> parse(input: String): T = format.decodeFromString(input)
}
