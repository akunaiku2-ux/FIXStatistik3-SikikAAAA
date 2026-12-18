package id.statforge.engine.api

import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineGatewayLoaderTest {
    private val classLoader = checkNotNull(javaClass.classLoader)

    @Test
    fun publicLoaderReturnsNullWhenBridgeIsAbsent() {
        assertNull(EngineGatewayLoader.load())
    }

    @Test
    fun missingClassReturnsNull() {
        assertNull(
            EngineGatewayLoader.load("id.statforge.bridge.DoesNotExist", classLoader),
        )
    }

    @Test
    fun validNoArgumentGatewayLoads() {
        val gateway = EngineGatewayLoader.load(ValidLoaderGateway::class.java.name, classLoader)

        assertTrue(gateway is ValidLoaderGateway)
    }

    @Test
    fun wrongTypeFailsInsteadOfPretendingBridgeIsAbsent() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(WrongLoaderGateway::class.java.name, classLoader)
        }

        assertTrue(error.message!!.contains("EngineGateway"))
    }

    @Test
    fun missingNoArgumentConstructorFailsClearly() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(
                NoDefaultConstructorLoaderGateway::class.java.name,
                classLoader,
            )
        }

        assertTrue(error.message!!.contains("no-argument constructor"))
    }

    @Test
    fun throwingConstructorFailsWithOriginalCause() {
        val error = assertThrows(IllegalStateException::class.java) {
            EngineGatewayLoader.load(ThrowingLoaderGateway::class.java.name, classLoader)
        }

        assertTrue(generateSequence(error as Throwable?) { it.cause }.any {
            it.message == "loader constructor failure"
        })
    }
}
