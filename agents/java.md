# Java

Java 8 or newer. In Maven Central: `io.github.jeka8833:blendshape-router`, or `-vrcft`, `-general` for one half. The package is always `io.github.jeka8833.blendshaperouter`, free functions are in the class `BlendshapeRouter`. The JAR has the
native libraries inside. Not for an ARM64 Java on Windows (an x64 Java that Windows 11 emulates should work, not tried) and not for Android.

The blocks below are one `main` method that `throws Exception`: every next one goes on with the program before it.

## Send a face

```java
import io.github.jeka8833.blendshaperouter.*;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

Router router = new Router(); // one for the whole program

// Where to. Discovery finds every running VRChat and ChilloutVR of this computer, also later ones.
router.discoverVrchat(VrchatOptions.defaults());
long unreal = router.connectLivelink("127.0.0.1:11111", LivelinkOptions.defaults());

// What the tracker gives, described once. The order is free, it is the order of every frame.
int face = router.addSource(Arrays.asList(Parameter.JAW_OPEN, Parameter.EYE_CLOSED_LEFT, Parameter.EYE_CLOSED_RIGHT));

float[] values = new float[3]; // used again for every frame
for (int step = 0; step < 10; step++) { // the loop of the tracker
    long captured = BlendshapeRouter.nowNs(); // when the camera took the picture; monotonic, not UTC
    values[0] = step / 10f;
    router.submitAt(face, captured, values);
    Thread.sleep(16);
}
```

`submit(source, values)` is the same with the time of the call. All 88 shapes in the order of VRCFaceTracking: `addSource(BlendshapeRouter.unifiedExpressions())`.

## Eyes from another device

```java
List<Parameter> looks = Arrays.asList(Parameter.EYE_ROTATION_LEFT, Parameter.EYE_ROTATION_RIGHT);
int eyes = router.addSource(looks);
Quaternion gaze = BlendshapeRouter.gazeToQuaternion(0.3f, -0.1f); // x to the own right, y up, -1 to 1
float[] rotations = {gaze.x, gaze.y, gaze.z, gaze.w, gaze.x, gaze.y, gaze.z, gaze.w}; // a rotation takes 4 places
router.submitAt(eyes, BlendshapeRouter.nowNs(), rotations);
router.clear(looks); // the device is lost: "no data", not 0
```

Every parameter belongs to one source for one moment: two sources that give the same parameter with the same time are an error.

## Filters

```java
router.setChain(BlendshapeRouter.unifiedExpressions(), Collections.singletonList(Step.noiseFilter(0.02)));
router.setChain(Collections.singletonList(Parameter.JAW_OPEN),
        Arrays.asList(Step.calibration(0.0, 0.05, 0.8), Step.oneEuro(1.0, 0.5, 1.0)));
router.setChain(Collections.singletonList(Parameter.JAW_OPEN), Collections.emptyList()); // none, the default
```

The steps run in the given order, for every parameter with its own memory. The list of steps: `agents/api.md`.

## Callbacks

```java
// Without a filter: only programs on this computer.
router.setConnectionFilter(request -> request.thisComputer ? Decision.ALLOW : Decision.DENY);

// Asked after every change of the avatar. The answer replaces all settings of the connection.
Map<String, ConnectionConfig> saved = new ConcurrentHashMap<>(); // the settings of the user, saved by the program
router.setAvatarConfigurator(request -> saved.getOrDefault(request.avatarId, ConnectionConfig.defaults()));
```

They run in a thread of the library and must answer within 2 seconds. Give every exception in them a text: without one the event says only `NullPointerException`.

## Events

```java
Optional<Long> game = Optional.empty();
for (Event e : router.pollEvents(100)) { // about once per second
    System.out.println(e.kind + " " + e.name + " " + e.address + " " + e.message);
    if (e.kind == EventKind.AVATAR_CHANGED) game = e.connection; // from now on its outputs are known
}
for (LogRecord record : BlendshapeRouter.pollLog(100)) System.out.println(record.level + " " + record.message);
```

## Settings of a connection

```java
ConnectionConfig config = router.config(unreal).withMode(SolverMode.EXACT).withDisabled(
        Collections.singletonList(Output.LIVELINK_CHEEK_PUFF), OutputPart.WHOLE, DisableMode.REPLACE);
router.configure(unreal, config);
router.startTest(unreal, Output.LIVELINK_JAW_OPEN); // moves only this output by itself
router.stopTest(unreal);
System.out.println(router.outputs(unreal).size() + " outputs, " + router.diagnostics(unreal).packets + " packets");
OutputInfo info = BlendshapeRouter.outputInfo(Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT); // range, and which shapes move it up and down
System.out.println(info.name + ": " + info.minimum + " to " + info.maximum);
router.disconnect(unreal);
```

## Any address of VRChat

```java
String hat = "/avatar/parameters/Hat";
if (game.isPresent() && router.oscNodes(game.get()).stream().anyMatch(node -> node.address.equals(hat))) {
    router.oscWrite(game.get(), Collections.singletonList(new OscWrite(hat, Collections.singletonList(new OscValue.Bool(true)))));
    Thread.sleep(200);
    OscReadResult answer = router.oscRead(game.get(), hat, 1000).join(); // a CompletableFuture; "written" does not mean "applied"
    if (answer.status == OscReadStatus.SUCCESS) System.out.println(((OscValue.Bool) answer.values.get(0)).value);
}
```

## Errors and the end

```java
try {
    router.submit(face, new float[]{0.5f}); // one number instead of three
} catch (RouterError e) { // not a checked exception
    if (e.code != ErrorCode.INVALID_ARGUMENT) throw e;
    System.out.println(e.getMessage());
}
router.shutdown(); // waits at most 1 second; after it calls give the error CLOSED, only pollEvents still works
router.close();    // frees the memory, only when no other thread uses the object
```

## Only the calculation, without network

```java
VrchatCalculator calculator = new VrchatCalculator();
calculator.setAvatar(Collections.singletonList(
        new AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.FLOAT32)), ConnectionConfig.defaults());
int shapes = calculator.addSource(Collections.singletonList(Parameter.JAW_OPEN));
List<CalculatedParameter> parameters = calculator.parameters(); // read again after setAvatar and configure
CalculatedFrame frame = calculator.calculateAt(shapes, BlendshapeRouter.nowNs(), new float[]{0.5f});
for (int i = 0; i < parameters.size(); i++) System.out.println(parameters.get(i).address + " = " + frame.values[i]);
calculator.close();
```

## Traps in Java

- Numbers of connections are `long`, numbers of sources are `int`. Lists are `java.util.List`, a frame is `float[]`.
- Fields are public and final: `event.avatarId`. What can be absent is an `Optional`.
- The number of an enum value is in its field `value`, not in `ordinal()`.
