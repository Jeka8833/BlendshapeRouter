// Everything a program with its own tracker needs. Java 8.
import io.github.jeka8833.blendshaperouter.*;

import java.util.Arrays;
import java.util.Collections;
import java.util.Optional;

public class Network {
    public static void main(String[] args) throws Exception {
        Router router = new Router();

        // 1. Processing chain: activation, then filters. One call for a group of parameters.
        router.setChain(BlendshapeRouter.unifiedExpressions(), Collections.singletonList(Step.noiseFilter(0.02)));
        router.setChain(Collections.singletonList(Parameter.JAW_OPEN),
                Arrays.asList(Step.calibration(0.0, 0.05, 0.8), Step.oneEuro(1.0, 0.5, 1.0)));

        // 2. Callbacks. They run in one background thread of the library.
        router.setConnectionFilter(request -> request.thisComputer ? Decision.ALLOW : Decision.DENY);
        router.setAvatarConfigurator(request -> {
            ConnectionConfig config = ConnectionConfig.defaults().withSmoothing(1.25, 2.0);
            if (!request.avatarId.equals("avtr_test")) return config;
            // this avatar has no working "suck" on the right cheek
            return config.withDisabled(Collections.singletonList(Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT),
                    OutputPart.LOWER, DisableMode.REPLACE);
        });

        // 3. Connections: found automatically or with a known address.
        router.discoverVrchat(VrchatOptions.defaults());
        long unreal = router.connectLivelink("127.0.0.1:11111", LivelinkOptions.defaults().withFrameRate(30000, 1001));
        long babble = router.connectBabble("127.0.0.1:8888", BabbleOptions.defaults().withRefresh(500));
        router.configure(babble, ConnectionConfig.defaults().withMode(SolverMode.EXACT));

        // 4. Frames from two devices with one common clock. The arrays are used again for every frame.
        int face = router.addSource(Arrays.asList(
                Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT));
        int eyes = router.addSource(Arrays.asList(
                Parameter.EYE_ROTATION_LEFT, Parameter.EYE_ROTATION_RIGHT, Parameter.EYE_CLOSED_LEFT));
        Quaternion gaze = BlendshapeRouter.gazeToQuaternion(0.3f, -0.1f);
        float[] eyeValues = {gaze.x, gaze.y, gaze.z, gaze.w, gaze.x, gaze.y, gaze.z, gaze.w, 0f};
        float[] faceValues = {0f, 0.5f, 0.5f};
        for (int frame = 0; frame < 3; frame++) {
            long captured = BlendshapeRouter.nowNs(); // the moment of the camera picture
            faceValues[0] = 0.1f * frame;
            router.submitAt(eyes, captured, eyeValues);
            router.submitAt(face, captured, faceValues);
        }
        router.submit(face, faceValues);                               // or let the library take the time
        router.clear(Collections.singletonList(Parameter.JAW_OPEN));   // "no data", which is not the same as 0

        // 5. Events are taken from a queue. Here: wait 5 s for VRChat. `cargo run -p examples --bin fake_game` can replace it.
        Optional<Long> vrchat = Optional.empty();
        for (int i = 0; i < 50 && !vrchat.isPresent(); i++) {
            Thread.sleep(100);
            for (Event e : router.pollEvents(100)) {
                System.out.println("event: " + e.kind + " " + e.name + " " + e.address + " " + e.avatarId + " " + e.message);
                if (e.kind == EventKind.AVATAR_CHANGED) vrchat = e.connection;
            }
        }

        // 6. Control of a connection, the same for every protocol.
        // Disable a parameter at any moment, for example from a button in the settings window.
        router.configure(unreal, router.config(unreal).withDisabled(
                Collections.singletonList(Output.LIVELINK_CHEEK_PUFF), OutputPart.WHOLE, DisableMode.REPLACE));
        router.configure(unreal, router.config(unreal).withEnabled(Collections.singletonList(Output.LIVELINK_CHEEK_PUFF)));
        router.startTest(unreal, Output.LIVELINK_JAW_OPEN);
        router.stopTest(unreal);
        for (ConnectionInfo c : router.connections()) System.out.println("connection: " + c.id + " " + c.protocol + " " + c.state);
        System.out.println("babble: " + router.config(babble).mode + " | packets: " + router.diagnostics(babble).packets);

        // 7. Any address of VRChat. "Written" does not mean "applied", so the value is read again.
        if (vrchat.isPresent()) {
            String hat = "/avatar/parameters/Hat";
            if (router.oscNodes(vrchat.get()).stream().anyMatch(n -> n.address.equals(hat))) {
                router.oscWrite(vrchat.get(), Collections.singletonList(
                        new OscWrite(hat, Collections.singletonList(new OscValue.Bool(true)))));
                Thread.sleep(200);
            }
            router.oscRead(vrchat.get(), hat, 1000)
                    .thenAccept(r -> System.out.println("read: " + r.status
                            + (r.status == OscReadStatus.SUCCESS ? " " + ((OscValue.Bool) r.values.get(0)).value : "")))
                    .get();
        }

        // 8. Errors are exceptions with a stable code.
        try {
            router.submit(face, new float[]{0.1f});
        } catch (RouterError e) {
            System.out.println("error: " + e.code + " - " + e.getMessage());
        }

        router.shutdown();
        router.close(); // frees the memory, only when no other thread uses the router
        System.out.println("java ok");
    }
}
