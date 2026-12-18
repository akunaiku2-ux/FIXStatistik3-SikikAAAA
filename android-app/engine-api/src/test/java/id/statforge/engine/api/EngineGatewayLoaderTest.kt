package id.statforge.engine.api

import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineGatewayLoaderTest {
    @Test
    fun publicLoaderReturnsNullWhenBridgeIsAbsent() {
        assertNull(EngineGatewayLoader.load())
    }

    @Test
    fun missingClassReturnsNull() {
        assertNull(EngineGatewayLoader.load("id.statforge.bridge.DoesNotExist", javaClass.classLoader))
    }

    @Test
    fun validNoArgumentGatewayLoads() {
        val gateway = EngineGatewayLoader.load(ValidLoaderGateway::class.java.name, javaClass.classLoader)

        assertTrue(gateway is ValidLoaderGateway)
    }

    @Test
    fun wrongTypeFailsInsteadOfPretendingBridgeIsAbsent() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(WrongLoaderGateway::class.java.name, javaClass.classLoader)
        }

        assertTrue(error.message!!.contains("EngineGateway"))
    }

    @Test
    fun missingNoArgumentConstructorFailsClearly() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(
                NoDefaultConstructorLoaderGateway::class.java.name,
                javaClass.classLoader,
            )
        }

        assertTrue(error.message!!.contains("no-argument constructor"))
    }

    @Test
    fun throwingConstructorFailsWithOriginalCause() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(ThrowingLoaderGateway::class.java.name, javaClass.classLoader)
        }

        assertTrue(generateSequence(error as Throwable?) { it.cause }.any {
            it.message == "loader constructor failure"
        })
    }
}
