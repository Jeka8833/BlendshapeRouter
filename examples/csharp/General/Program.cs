// Only the component "general": no VRChat inside. The code is the same as with the full package.
using BlendshapeRouter;

using var router = new Router();
ulong unreal = router.ConnectLivelink("127.0.0.1:11111", LivelinkOptions.Defaults());
// The modules of VRCFaceTracking for MeowFace and FoxyFace tell about themselves, other programs have a known address.
router.DiscoverMeowface(MeowfaceOptions.Defaults());
router.DiscoverFoxyface(FoxyfaceOptions.Defaults());
uint face = router.AddSource([Parameter.JawOpen]);
router.Submit(face, [0.5f]);
router.StopDiscovery(Protocol.Meowface);
if (!router.Connections().Any(c => c.Id == unreal)) throw new Exception("closed");
router.Shutdown();
Console.WriteLine("c# general ok");
