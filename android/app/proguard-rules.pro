# Sirkaf Phase 3 R8 keep rules (JNA + Mozilla UniFFI Kotlin direct-mapping bindings).

# JNA loads libjnidispatch.so and performs direct-mapping for UniFFI extern
# functions; keep JNA runtime classes and native method names intact.
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}
-dontwarn java.awt.**

# UniFFI generated bindings use JNA Native.register(UniffiLib::class.java, ...)
# which resolves native symbols by Java method names via reflection.
-keep class uniffi.sirkaf.** { *; }
-keepclassmembers class uniffi.sirkaf.** { *; }
