"""Only the component "general": no VRChat inside. The code is the same as with the full package."""
from blendshape_router import FoxyfaceOptions, LivelinkOptions, MeowfaceOptions, Parameter, Protocol, Router

router = Router()
unreal = router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults())
# The modules of VRCFaceTracking for MeowFace and FoxyFace tell about themselves, other programs have a known address.
router.discover_meowface(MeowfaceOptions.defaults())
router.discover_foxyface(FoxyfaceOptions.defaults())
face = router.add_source([Parameter.JAW_OPEN])
router.submit(face, [0.5])
router.stop_discovery(Protocol.MEOWFACE)
assert unreal in [c.id for c in router.connections()]
router.shutdown()
print("python general ok")
