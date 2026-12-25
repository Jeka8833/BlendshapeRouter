// Both callbacks from Java 8. Arguments: name, OSC and OSCQuery address of `fake_game`.
import io.github.jeka8833.blendshaperouter.*;

import java.util.*;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;

public class Callbacks {
    static void await(String what, BooleanSupplier condition) throws Exception {
        long end = System.nanoTime() + 5_000_000_000L;
        while (!condition.getAsBoolean()) {
            if (System.nanoTime() > end) throw new IllegalStateException("waited too long: " + what);
            Thread.sleep(5);
        }
    }
    static List<String> errors(Router router) {
        List<String> result = new ArrayList<>();
        for (Event e : router.pollEvents(1000)) if (e.kind == EventKind.FAILED) result.add(e.error.get() + ": " + e.message);
        return result;
    }
    static boolean failed(Router router, String text) { return errors(router).stream().anyMatch(m -> m.contains(text)); }
    static void avatar(Router router, long connection, String id) {
        router.oscWrite(connection, Collections.singletonList(
                new OscWrite("/avatar/change", Collections.singletonList(new OscValue.Text(id)))));
    }
    static volatile String mode = "usual";
    static volatile CountDownLatch release = new CountDownLatch(1);
    static final List<String> calls = new CopyOnWriteArrayList<>();
    static final ConnectionConfig ONLY = ConnectionConfig.defaults().withDisabled(
            Collections.singletonList(Output.VRC_V2_EYE_LEFT_X), OutputPart.WHOLE, DisableMode.REMOVE)
            .withEnabled(Collections.singletonList(Output.VRC_NATIVE_EYES_CLOSED_AMOUNT));

    static AvatarConfigurator configurator(Router router) {
        return request -> {
            calls.add(request.avatarId);
            if (mode.equals("exception")) throw new IllegalStateException("from the avatar callback");
            if (mode.equals("late")) {
                try { release.await(10, TimeUnit.SECONDS); } catch (InterruptedException e) { throw new RuntimeException(e); }
            }
            if (mode.equals("inside")) {
                router.config(request.connection);
                router.pollEvents(1);
                router.shutdown();
            }
            return ONLY;
        };
    }

    public static void main(String[] args) throws Exception {
        String name = args[0], osc = args[1];
        Optional<String> oscquery = Optional.of(args[2]);
        VrchatOptions options = VrchatOptions.defaults().withAvatarPoll(50);

        int[] count = {0};
        ConnectionFilter filter = request -> {
            if (!request.name.equals(name)) return Decision.DENY;
            if (count[0]++ == 0) throw new IllegalStateException("from the filter");
            return Decision.ALLOW;
        };
        Router first = new Router();
        first.setConnectionFilter(filter);
        first.discoverVrchat(options);
        await("the exception of the filter", () -> failed(first, "filter failed"));
        first.shutdown();
        Router second = new Router();
        second.setConnectionFilter(filter);
        second.discoverVrchat(options);
        await("the connection", () -> second.connections().size() == 1);
        second.shutdown();

        Router router = new Router();
        router.setAvatarConfigurator(configurator(router));
        long connection = router.connectVrchat(osc, oscquery, options);
        await("the settings", () -> router.config(connection).disabled.size() == 1);
        if (!router.config(connection).enabled.equals(ONLY.enabled) || ONLY.enabled.size() != 1) {
            throw new IllegalStateException("enabled");
        }
        mode = "exception";
        avatar(router, connection, "avtr_a");
        await("the default settings", () -> router.config(connection).disabled.isEmpty());
        await("the event", () -> failed(router, "CALLBACK: the avatar callback failed: ")); // it comes after the settings
        mode = "late";
        avatar(router, connection, "avtr_b");
        await("the end of the time", () -> failed(router, "no answer"));
        release.countDown();
        await("the late answer", () -> router.config(connection).disabled.size() == 1);
        release = new CountDownLatch(1);
        calls.clear();
        avatar(router, connection, "avtr_c");
        await("the call", () -> calls.equals(Collections.singletonList("avtr_c")));
        avatar(router, connection, "avtr_d");
        Thread.sleep(300);
        release.countDown();
        await("the second call", () -> calls.equals(Arrays.asList("avtr_c", "avtr_d")));
        mode = "inside";
        avatar(router, connection, "avtr_e");
        await("the shutdown from the inside", () -> {
            try { router.connections(); return false; } catch (RouterError e) { return e.code == ErrorCode.CLOSED; }
        });

        mode = "late";
        release = new CountDownLatch(1);
        calls.clear();
        Router last = new Router();
        last.setAvatarConfigurator(configurator(last));
        last.connectVrchat(osc, oscquery, options);
        await("the call", () -> calls.size() == 1);
        long start = System.nanoTime();
        last.shutdown();
        if (System.nanoTime() - start > 500_000_000L) throw new IllegalStateException("the shutdown waited for the callback");
        release.countDown();
        System.out.println("java callbacks ok");
    }
}
