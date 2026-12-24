# C#

.NET 10. `dotnet add package BlendshapeRouter`, or `.Vrcft`, `.General` for one half. The namespace is always `BlendshapeRouter`, free functions are in the static class `BlendshapeRouterLibrary`.

The blocks below are one program with top-level statements: every next one goes on with the program before it.

## Send a face

```csharp
using BlendshapeRouter;

using var router = new Router(); // one for the whole program

// Where to. Discovery finds every running VRChat and ChilloutVR of this computer, also later ones.
router.DiscoverVrchat(VrchatOptions.Defaults());
ulong unreal = router.ConnectLivelink("127.0.0.1:11111", LivelinkOptions.Defaults());

// What the tracker gives, described once. The order is free, it is the order of every frame.
uint face = router.AddSource([Parameter.JawOpen, Parameter.EyeClosedLeft, Parameter.EyeClosedRight]);

float[] values = new float[3]; // used again for every frame
for (int step = 0; step < 10; step++) // the loop of the tracker
{
    long captured = BlendshapeRouterLibrary.NowNs(); // when the camera took the picture; monotonic, not UTC
    values[0] = step / 10f;
    router.SubmitAt(face, captured, values);
    Thread.Sleep(16);
}
```

`Submit(source, values)` is the same with the time of the call. All 88 shapes in the order of VRCFaceTracking: `AddSource(BlendshapeRouterLibrary.UnifiedExpressions())`.

## Eyes from another device

```csharp
uint eyes = router.AddSource([Parameter.EyeRotationLeft, Parameter.EyeRotationRight]);
Quaternion gaze = BlendshapeRouterLibrary.GazeToQuaternion(0.3f, -0.1f); // x to the own right, y up, -1 to 1
float[] rotations = [gaze.X, gaze.Y, gaze.Z, gaze.W, gaze.X, gaze.Y, gaze.Z, gaze.W]; // a rotation takes 4 places
router.SubmitAt(eyes, BlendshapeRouterLibrary.NowNs(), rotations);
router.Clear([Parameter.EyeRotationLeft, Parameter.EyeRotationRight]); // the device is lost: "no data", not 0
```

Every parameter belongs to one source for one moment: two sources that give the same parameter with the same time are an error.

`BlendshapeRouter.Quaternion` has the same name as `System.Numerics.Quaternion`. If a file uses both, write `using Quaternion = BlendshapeRouter.Quaternion;`.

## Filters

```csharp
router.SetChain(BlendshapeRouterLibrary.UnifiedExpressions(), [Step.NoiseFilter(0.02)]);
router.SetChain([Parameter.JawOpen], [Step.Calibration(0.0, 0.05, 0.8), Step.OneEuro(1.0, 0.5, 1.0)]);
router.SetChain([Parameter.JawOpen], []); // none, the default
```

The steps run in the given order, for every parameter with its own memory. The list of steps: `agents/api.md`.

## Callbacks

```csharp
router.SetConnectionFilter(new LocalOnly());
router.SetAvatarConfigurator(new AvatarSettings());
```

```csharp
/// Without a filter: only programs on this computer.
class LocalOnly : ConnectionFilter
{
    public Decision OnConnection(ConnectionRequest request) => request.ThisComputer ? Decision.Allow : Decision.Deny;
}
```

```csharp
/// Asked after every change of the avatar. The answer replaces all settings of the connection.
class AvatarSettings : AvatarConfigurator
{
    // The settings of the user, saved by the program.
    private readonly System.Collections.Concurrent.ConcurrentDictionary<string, ConnectionConfig> saved = new();

    public ConnectionConfig OnAvatar(AvatarRequest request) =>
        saved.TryGetValue(request.AvatarId, out ConnectionConfig config) ? config : ConnectionConfig.Defaults();
}
```

`ConnectionFilter` and `AvatarConfigurator` are interfaces. The methods run in a thread of the library and must answer within 2 seconds.

## Events

```csharp
ulong? game = null;
foreach (Event e in router.PollEvents(100)) // about once per second
{
    Console.WriteLine($"{e.Kind} {e.Name} {e.Address} {e.Message}");
    if (e.Kind == EventKind.AvatarChanged) game = e.Connection; // from now on its outputs are known
}
foreach (LogRecord record in BlendshapeRouterLibrary.PollLog(100)) Console.WriteLine($"{record.Level} {record.Message}");
```

## Settings of a connection

```csharp
ConnectionConfig config = router.Config(unreal).WithMode(SolverMode.Exact)
    .WithDisabled([Output.LivelinkCheekPuff], OutputPart.Whole, DisableMode.Replace);
router.Configure(unreal, config);
router.StartTest(unreal, Output.LivelinkJawOpen); // moves only this output by itself
router.StopTest(unreal);
Console.WriteLine($"{router.Outputs(unreal).Length} outputs, {router.Diagnostics(unreal).Packets} packets");
OutputInfo info = BlendshapeRouterLibrary.OutputInfo(Output.VrcV2CheekPuffSuckRight); // range, and which shapes move it up and down
Console.WriteLine($"{info.Name}: {info.Minimum} to {info.Maximum}");
router.Disconnect(unreal);
```

## Any address of VRChat

```csharp
const string hat = "/avatar/parameters/Hat";
if (game is ulong id && router.OscNodes(id).Any(node => node.Address == hat))
{
    router.OscWrite(id, [new OscWrite(hat, [new OscValue.Bool(true)])]);
    await Task.Delay(200);
    OscReadResult answer = await router.OscRead(id, hat, 1000); // "written" does not mean "applied"
    if (answer.Status == OscReadStatus.Success && answer.Values[0] is OscValue.Bool value) Console.WriteLine(value.Value);
}
```

## Errors and the end

```csharp
try
{
    router.Submit(face, [0.5f]); // one number instead of three
}
catch (RouterErrorException e) when (e.Error.Code == ErrorCode.InvalidArgument)
{
    Console.WriteLine(e.Message);
}
router.Shutdown(); // waits at most 1 second; after it calls give the error Closed, only PollEvents still works
```

`Dispose` frees the memory: only when no other thread uses the object.

## Only the calculation, for VRCFaceTracking and programs with their own OSC

```csharp
using var calculator = new VrchatCalculator();
calculator.SetAvatar([new AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.Float32)], ConnectionConfig.Defaults());
uint shapes = calculator.AddSource(BlendshapeRouterLibrary.UnifiedExpressions()); // the order of UnifiedExpressions in VRCFaceTracking
CalculatedParameter[] parameters = calculator.Parameters(); // read again after SetAvatar and Configure
CalculatedFrame frame = calculator.CalculateAt(shapes, BlendshapeRouterLibrary.NowNs(), new float[88]);
for (int i = 0; i < parameters.Length; i++) Console.WriteLine($"{parameters[i].Address} = {frame.Values[i]}");
```

VRCFaceTracking has other units: `EyeClosedLeft = 1 - Openness`, `PupilDiameterLeft = PupilDiameter_MM / 10`.

## Traps in C#

- After an update of the package compile the program again. A new DLL next to an old program can fail.
- Settings are `readonly record struct`. Begin with `Defaults()`: `default(LivelinkOptions)` has zeros and `null`, which are not the default settings. `with` and the `With*` methods both work.
- `BoltException`, `BoltFFIResult` and `*Proxy` are parts of the generator, not of the API.
