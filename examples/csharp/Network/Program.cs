// Everything a program with its own tracker needs.
using BlendshapeRouter;

using var router = new Router();

// 1. Processing chain: activation, then filters. One call for a group of parameters.
router.SetChain(BlendshapeRouterLibrary.UnifiedExpressions(), [Step.NoiseFilter(0.02)]);
router.SetChain([Parameter.JawOpen], [Step.Calibration(0.0, 0.05, 0.8), Step.OneEuro(1.0, 0.5, 1.0)]);

// 2. Callbacks. They run in one background thread of the library.
router.SetConnectionFilter(new LocalOnly());
router.SetAvatarConfigurator(new AvatarSettings());

// 3. Connections: found automatically or with a known address.
router.DiscoverVrchat(VrchatOptions.Defaults());
ulong unreal = router.ConnectLivelink("127.0.0.1:11111", LivelinkOptions.Defaults().WithFrameRate(30000, 1001));
ulong babble = router.ConnectBabble("127.0.0.1:8888", BabbleOptions.Defaults() with { RefreshMs = 500 });
router.Configure(babble, ConnectionConfig.Defaults().WithMode(SolverMode.Exact));

// 4. Frames from two devices with one common clock. The arrays are used again for every frame.
uint face = router.AddSource([Parameter.JawOpen, Parameter.MouthCornerPullLeft, Parameter.MouthCornerPullRight]);
uint eyes = router.AddSource([Parameter.EyeRotationLeft, Parameter.EyeRotationRight, Parameter.EyeClosedLeft]);
Quaternion gaze = BlendshapeRouterLibrary.GazeToQuaternion(0.3f, -0.1f);
float[] eyeValues = [gaze.X, gaze.Y, gaze.Z, gaze.W, gaze.X, gaze.Y, gaze.Z, gaze.W, 0f];
float[] faceValues = [0f, 0.5f, 0.5f];
for (int frame = 0; frame < 3; frame++)
{
    long captured = BlendshapeRouterLibrary.NowNs(); // the moment of the camera picture
    faceValues[0] = 0.1f * frame;
    router.SubmitAt(eyes, captured, eyeValues);
    router.SubmitAt(face, captured, faceValues);
}
router.Submit(face, faceValues);    // or let the library take the time
router.Clear([Parameter.JawOpen]);  // "no data", which is not the same as 0

// 5. Events are taken from a queue. Here: wait 5 s for VRChat. `cargo run -p examples --bin fake_game` can replace it.
ulong? vrchat = null;
for (int i = 0; i < 50 && vrchat is null; i++)
{
    Thread.Sleep(100);
    foreach (Event e in router.PollEvents(100))
    {
        Console.WriteLine($"event: {e.Kind} {e.Name} {e.Address} {e.AvatarId} {e.Message}");
        if (e.Kind == EventKind.AvatarChanged) vrchat = e.Connection;
    }
}

// 6. Control of a connection, the same for every protocol.
// Disable a parameter at any moment, for example from a button in the settings window.
router.Configure(unreal, router.Config(unreal).WithDisabled([Output.LivelinkCheekPuff], OutputPart.Whole, DisableMode.Replace));
router.Configure(unreal, router.Config(unreal).WithEnabled([Output.LivelinkCheekPuff]));
router.StartTest(unreal, Output.LivelinkJawOpen);
router.StopTest(unreal);
Console.WriteLine("connections: " + string.Join(", ", router.Connections().Select(c => $"{c.Id} {c.Protocol} {c.State}")));
Console.WriteLine($"babble: {router.Config(babble).Mode} | packets: {router.Diagnostics(babble).Packets}");

// 7. Any address of VRChat. "Written" does not mean "applied", so the value is read again.
if (vrchat is ulong id)
{
    const string hat = "/avatar/parameters/Hat";
    if (router.OscNodes(id).Any(n => n.Address == hat))
    {
        router.OscWrite(id, [new OscWrite(hat, [new OscValue.Bool(true)])]);
        await Task.Delay(200);
    }
    OscReadResult read = await router.OscRead(id, hat, 1000);
    Console.WriteLine($"read: {read.Status} {string.Join(", ", read.Values.AsEnumerable())}");
}

// 8. Errors are exceptions with a stable code.
try { router.Submit(face, [0.1f]); }
catch (RouterErrorException e) { Console.WriteLine($"error: {e.Error.Code} - {e.Message}"); }

router.Shutdown();
Console.WriteLine("c# ok");

class LocalOnly : ConnectionFilter
{
    public Decision OnConnection(ConnectionRequest request) => request.ThisComputer ? Decision.Allow : Decision.Deny;
}

class AvatarSettings : AvatarConfigurator
{
    public ConnectionConfig OnAvatar(AvatarRequest request)
    {
        var config = ConnectionConfig.Defaults().WithSmoothing(1.25, 2.0);
        return request.AvatarId == "avtr_test" // this avatar has no working "suck" on the right cheek
            ? config.WithDisabled([Output.VrcV2CheekPuffSuckRight], OutputPart.Lower, DisableMode.Replace)
            : config;
    }
}
