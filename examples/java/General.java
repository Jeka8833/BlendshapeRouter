// Only the component "general": no VRChat inside. The code is the same as with the full package. Java 8.
import io.github.jeka8833.blendshaperouter.*;

import java.util.Collections;

public class General {
    public static void main(String[] args) {
        try (Router router = new Router()) {
            long unreal = router.connectLivelink("127.0.0.1:11111", LivelinkOptions.defaults());
            // The modules of VRCFaceTracking for MeowFace and FoxyFace tell about themselves, other programs have a known address.
            router.discoverMeowface(MeowfaceOptions.defaults());
            router.discoverFoxyface(FoxyfaceOptions.defaults());
            int face = router.addSource(Collections.singletonList(Parameter.JAW_OPEN));
            router.submit(face, new float[]{0.5f});
            router.stopDiscovery(Protocol.MEOWFACE);
            if (router.connections().stream().noneMatch(c -> c.id == unreal)) throw new IllegalStateException("closed");
            router.shutdown();
            System.out.println("java general ok");
        }
    }
}
