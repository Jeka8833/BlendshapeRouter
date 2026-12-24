// Written by hand. tools/pack.sh puts it into every Java package and calls it after the native library is loaded.
package io.github.jeka8833.blendshaperouter;

final class VersionCheck {
    private static final String EXPECTED = "@VERSION@";

    private VersionCheck() {}

    static void run() {
        String found;
        try {
            found = BlendshapeRouter.version();
        } catch (UnsatisfiedLinkError e) {
            found = "unknown";
        }
        if (!EXPECTED.equals(found)) {
            throw new UnsatisfiedLinkError("BlendshapeRouter: the Java part has the version " + EXPECTED
                    + ", the native library " + found + ". Take both from one package.");
        }
    }
}
