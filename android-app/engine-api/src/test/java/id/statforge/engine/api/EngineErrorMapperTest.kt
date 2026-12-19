package id.statforge.engine.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineErrorMapperTest {
    @Test
    fun validErrorMapsHumanFieldsWithoutTechnicalDetails() {
        val human = EngineErrorMapper.fromJson(fixture("error.json"))

        assertEquals("E_SINGULAR_MATRIX", human.code)
        assertEquals("The singular matrix cannot be analyzed", human.messageEn)
        assertEquals("enable_ridge", human.suggestedActions.single().actionId)
        assertFalse(human.toString().contains("SECRET-TECHNICAL-MARKER"))
        assertFalse(human.toString().contains("xTx"))
    }

    @Test
    fun malformedErrorUsesSafeFallbackWithoutRawInput() {
        val human = EngineErrorMapper.fromJson(
            "{\"code\":\"E_INTERNAL\",\"technical\":\"RAW-SECRET\"",
        )

        assertEquals("E_INTERNAL", human.code)
        assertEquals("The statistics engine could not complete the request.", human.messageEn)
        assertTrue(human.suggestedActions.isEmpty())
        assertFalse(human.toString().contains("RAW-SECRET"))
    }

    @Test
    fun futureErrorCodeRemainsAdditive() {
        val human = EngineErrorMapper.fromJson(
            """
            {
                "code": "E_FUTURE",
                "message_id": "Pesan masa depan",
                "message_en": "Future message",
                "technical": "hidden"
            }
            """.trimIndent(),
        )

        assertEquals("E_FUTURE", human.code)
        assertEquals("Future message", human.messageEn)
        assertFalse(human.toString().contains("hidden"))
    }

    @Test
    fun blankActionLabelsDoNotBecomeDeadActions() {
        val human = EngineErrorMapper.fromJson(
            """
            {
                "code": "E_INVALID_REQUEST",
                "message_id": "Permintaan tidak valid",
                "message_en": "Invalid request",
                "suggested_actions": [
                    {
                        "action_id": "valid_action",
                        "label_id": "Aksi valid",
                        "label_en": "Valid action",
                        "payload": {}
                    },
                    {
                        "action_id": "blank_action",
                        "label_id": "Aksi kosong",
                        "label_en": "",
                        "payload": {}
                    }
                ]
            }
            """.trimIndent(),
        )

        assertEquals(listOf("valid_action"), human.suggestedActions.map { it.actionId })
    }

    @Test
    fun exceptionMapperUsesStructuredErrorJson() {
        val exception = EngineException(fixture("error.json"))

        val human = EngineErrorMapper.fromException(exception)

        assertEquals("E_SINGULAR_MATRIX", human.code)
        assertFalse(human.toString().contains("SECRET-TECHNICAL-MARKER"))
    }

    private fun fixture(name: String): String {
        val resource = requireNotNull(javaClass.getResource("/fixtures/$name")) {
            "Missing fixture $name"
        }
        return resource.readText()
    }
}
