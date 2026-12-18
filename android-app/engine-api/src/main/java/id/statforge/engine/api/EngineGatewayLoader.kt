package id.statforge.engine.api

/** Loads the optional PLATFORM bridge without adding a compile-time dependency on it. */
object EngineGatewayLoader {
    private const val BRIDGE_CLASS_NAME = "id.statforge.bridge.NativeEngineGateway"

    /**
     * Returns null only when the bridge class is absent.
     *
     * A present but incompatible or failing bridge throws [IllegalStateException] so a broken
     * installation is not silently presented as an unavailable engine.
     */
    fun load(): EngineGateway? {
        val classLoader = checkNotNull(EngineGatewayLoader::class.java.classLoader) {
            "Engine API class loader is unavailable"
        }
        return load(BRIDGE_CLASS_NAME, classLoader)
    }

    internal fun load(className: String, classLoader: ClassLoader): EngineGateway? {
        val candidate = try {
            Class.forName(className, true, classLoader)
        } catch (_: ClassNotFoundException) {
            return null
        }
        if (!EngineGateway::class.java.isAssignableFrom(candidate)) {
            throw IllegalStateException("$className does not implement EngineGateway")
        }
        val constructor = try {
            candidate.getConstructor()
        } catch (error: NoSuchMethodException) {
            throw IllegalStateException(
                "$className must expose a public no-argument constructor",
                error,
            )
        }
        val instance = try {
            constructor.newInstance()
        } catch (error: ReflectiveOperationException) {
            throw IllegalStateException("Could not construct $className", error)
        }
        return instance as EngineGateway
    }
}
