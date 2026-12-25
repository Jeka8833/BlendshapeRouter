// Both callbacks from C#. Arguments: name, OSC and OSCQuery address of `fake_game`.
using System.Collections.Concurrent;
using BlendshapeRouter;

string name = args[0], osc = args[1], oscquery = args[2];
VrchatOptions options = VrchatOptions.Defaults() with { AvatarPollMs = 50 };

var filter = new Filter(name);
var first = new Router();
first.SetConnectionFilter(filter);
first.DiscoverVrchat(options);
Wait("the exception of the filter", () => Failed(first, "filter failed: from the filter"));
first.Shutdown();
var second = new Router();
second.SetConnectionFilter(filter);
second.DiscoverVrchat(options);
Wait("the connection", () => second.Connections().Length == 1);
second.Shutdown();

var router = new Router();
var settings = new Settings(router);
router.SetAvatarConfigurator(settings);
ulong connection = router.ConnectVrchat(osc, oscquery, options);
Wait("the settings", () => router.Config(connection).Disabled.Length == 1);
if (!router.Config(connection).Enabled.SequenceEqual([Output.VrcNativeEyesClosedAmount])) throw new Exception("enabled");
settings.Mode = "exception";
Avatar("avtr_a");
Wait("the default settings", () => router.Config(connection).Disabled.Length == 0);
Wait("the event", () => Failed(router, "from the avatar callback")); // it comes after the settings
settings.Mode = "late";
Avatar("avtr_b");
Wait("the end of the time", () => Failed(router, "no answer"));
settings.Release.Set();
Wait("the late answer", () => router.Config(connection).Disabled.Length == 1);
settings.Release.Reset();
settings.Calls.Clear();
Avatar("avtr_c");
Wait("the call", () => settings.Calls.SequenceEqual(["avtr_c"]));
Avatar("avtr_d");
Thread.Sleep(300);
settings.Release.Set();
Wait("the second call", () => settings.Calls.SequenceEqual(["avtr_c", "avtr_d"]));
settings.Mode = "inside";
Avatar("avtr_e");
Wait("the shutdown from the inside", () =>
{
    try { router.Connections(); return false; }
    catch (RouterErrorException e) { return e.Error.Code == ErrorCode.Closed; }
});

var last = new Router();
var slow = new Settings(last) { Mode = "late" };
last.SetAvatarConfigurator(slow);
last.ConnectVrchat(osc, oscquery, options);
Wait("the call", () => slow.Calls.Count == 1);
long start = Environment.TickCount64;
last.Shutdown();
if (Environment.TickCount64 - start > 500) throw new Exception("the shutdown waited for the callback");
slow.Release.Set();
Console.WriteLine("c# callbacks ok");

void Avatar(string id) => router.OscWrite(connection, [new OscWrite("/avatar/change", [new OscValue.Text(id)])]);

static void Wait(string what, Func<bool> condition)
{
    long end = Environment.TickCount64 + 5000;
    while (!condition())
    {
        if (Environment.TickCount64 > end) throw new Exception("waited too long: " + what);
        Thread.Sleep(5);
    }
}

static bool Failed(Router router, string text) =>
    router.PollEvents(1000).Any(e => e.Kind == EventKind.Failed && e.Error == ErrorCode.Callback && e.Message.Contains(text));

class Filter(string name) : ConnectionFilter
{
    private int count;
    public Decision OnConnection(ConnectionRequest request)
    {
        if (request.Name != name) return Decision.Deny;
        return count++ == 0 ? throw new Exception("from the filter") : Decision.Allow;
    }
}

class Settings(Router router) : AvatarConfigurator
{
    public volatile string Mode = "usual";
    public readonly ManualResetEvent Release = new(false);
    public readonly ConcurrentQueue<string> Calls = new();
    public ConnectionConfig OnAvatar(AvatarRequest request)
    {
        Calls.Enqueue(request.AvatarId);
        if (Mode == "exception") throw new Exception("from the avatar callback");
        if (Mode == "late") Release.WaitOne(10000);
        if (Mode == "inside")
        {
            router.Config(request.Connection);
            router.PollEvents(1);
            router.Shutdown();
        }
        return ConnectionConfig.Defaults().WithDisabled([Output.VrcV2EyeLeftX], OutputPart.Whole, DisableMode.Remove)
            .WithEnabled([Output.VrcNativeEyesClosedAmount]);
    }
}
