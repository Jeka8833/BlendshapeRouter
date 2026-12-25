# BlendshapeRouter for Unreal Engine, Warudo and VRCFaceTracking

Sends one tracked face to several programs at the same time, each in its own form: Unreal Engine (as Live Link Face), Warudo and others that understand iFacialMocap or Facemotion3D, and VRCFaceTracking (as MeowFace, FoxyFace or Project Babble). For C#, Java, Python and Rust.

This is the small package, without VRChat and ChilloutVR. The [full one](https://github.com/Jeka8833/BlendshapeRouter#readme) has them too. The code is the same, so you can change later. Take only one of them.

**[Documentation](https://blendshaperouter.jeka8833.pp.ua/programs/overview/)** · [All shapes with pictures](https://blendshaperouter.jeka8833.pp.ua/reference/shapes/) · [Releases](https://github.com/Jeka8833/BlendshapeRouter/releases) · [Questions and bugs](https://github.com/Jeka8833/BlendshapeRouter/issues)

![BlendshapeRouter sends to Unreal Engine on port 11111, to Warudo and similar programs on port 49983, and to VRCFaceTracking: the modules MeowFace and FoxyFace are found by themselves, Project Babble is on port 8888.](../../docs/images/general.svg)

**Platforms:** 64-bit Windows, Linux and macOS. 32-bit systems only with Rust. [Table of all platforms](../../README.md#platforms)

## What to switch on

| Program | What the user does | Tried with |
|---|---|---|
| [Unreal Engine](https://blendshaperouter.jeka8833.pp.ua/programs/unreal-engine/) | The plugin **Apple ARKit Face Support**. Then the face appears in the window **Live Link** | Unreal Engine 5.8, a MetaHuman |
| [Warudo](https://blendshaperouter.jeka8833.pp.ua/programs/warudo/) and others with iFacialMocap or Facemotion3D | Choose iFacialMocap as the tracker of the face | Warudo 0.15.1 |
| [VRCFaceTracking](https://blendshaperouter.jeka8833.pp.ua/programs/vrcfacetracking/) | Install one of the modules: FoxyFace takes all 88 shapes, MeowFace fewer, Project Babble mostly the mouth | not in the real program yet |

The library connects by itself only to programs on this computer, until you [allow more](https://blendshaperouter.jeka8833.pp.ua/guides/connections/#allow-another-computer).

## Your first face

No tracker is needed. For ten seconds a face in Unreal Engine and in Warudo smiles and moves its mouth. A program that is not running does not matter, leave out what you do not need.

<details open>
<summary><b>C#</b></summary>

.NET 10:

```sh
dotnet add package BlendshapeRouter.General
```

```csharp
using System.Diagnostics;
using BlendshapeRouter;

using var router = new Router(); // one for the whole program

// Where to
router.ConnectLivelink("127.0.0.1:11111", LivelinkOptions.Defaults().WithSubject("MyFace"));
router.ConnectIfacialmocap("127.0.0.1:49983", IfacialmocapOptions.Defaults().WithFacemotion3d(false)); // Warudo needs `false`
router.DiscoverFoxyface(FoxyfaceOptions.Defaults()); // VRCFaceTracking with the module FoxyFace

// What you give, in this order
uint face = router.AddSource([Parameter.JawOpen, Parameter.MouthCornerPullLeft, Parameter.MouthCornerPullRight]);

var clock = Stopwatch.StartNew();
while (clock.Elapsed.TotalSeconds < 10)
{
    float mouth = MathF.Sin((float)clock.Elapsed.TotalSeconds * 3) / 2 + 0.5f; // from 0 to 1 and back
    router.Submit(face, [mouth, 1, 1]);
    Thread.Sleep(16);
}
router.Shutdown();
```

</details>

<details>
<summary><b>Java</b></summary>

Java 8 or newer. It is in Maven Central, the native libraries are inside. For Gradle:

```kotlin
implementation("io.github.jeka8833:blendshape-router-general:0.1.1")
```

```java
import io.github.jeka8833.blendshaperouter.*;
import java.util.Arrays;

public class FirstFace {
    public static void main(String[] args) throws InterruptedException {
        Router router = new Router(); // one for the whole program

        // Where to
        router.connectLivelink("127.0.0.1:11111", LivelinkOptions.defaults().withSubject("MyFace"));
        router.connectIfacialmocap("127.0.0.1:49983", IfacialmocapOptions.defaults().withFacemotion3d(false)); // Warudo needs `false`
        router.discoverFoxyface(FoxyfaceOptions.defaults()); // VRCFaceTracking with the module FoxyFace

        // What you give, in this order
        int face = router.addSource(Arrays.asList(
                Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT));

        long start = System.nanoTime();
        for (double time = 0; time < 10; time = (System.nanoTime() - start) / 1e9) {
            float mouth = (float) (Math.sin(time * 3) / 2 + 0.5); // from 0 to 1 and back
            router.submit(face, new float[]{mouth, 1, 1});
            Thread.sleep(16);
        }
        router.shutdown();
        router.close();
    }
}
```

</details>

<details>
<summary><b>Python</b></summary>

Python 3.11 or newer:

```sh
pip install blendshape-router-general
```

```python
import math
import time

from blendshape_router import *

router = Router()  # one for the whole program

# Where to
router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults().with_subject("MyFace"))
router.connect_ifacialmocap("127.0.0.1:49983", IfacialmocapOptions.defaults().with_facemotion3d(False))  # Warudo needs `False`
router.discover_foxyface(FoxyfaceOptions.defaults())  # VRCFaceTracking with the module FoxyFace

# What you give, in this order
face = router.add_source([Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT])

start = time.monotonic()
while (now := time.monotonic() - start) < 10:
    mouth = math.sin(now * 3) / 2 + 0.5  # from 0 to 1 and back
    router.submit(face, [mouth, 1.0, 1.0])
    time.sleep(1 / 60)

router.shutdown()
```

</details>

<details>
<summary><b>Rust</b></summary>

Rust 1.100 or newer:

```sh
cargo add blendshape-router-core blendshape-router-general
```

```rust
use blendshape_router_core::*;
use blendshape_router_general::*;
use std::time::{Duration, Instant};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let router = Router::new(); // one for the whole program

    // Where to
    connect_livelink(&router, "127.0.0.1:11111".parse()?, LivelinkOptions::new().with_subject("MyFace".into()))?;
    let warudo = IfacialmocapOptions::new().with_facemotion3d(false); // Warudo needs `false`
    connect_ifacialmocap(&router, "127.0.0.1:49983".parse()?, warudo)?;
    discover_foxyface(&router, FoxyfaceOptions::new())?; // VRCFaceTracking with the module FoxyFace

    // What you give, in this order
    let face = router.add_source(&[Parameter::JawOpen, Parameter::MouthCornerPullLeft, Parameter::MouthCornerPullRight])?;

    let start = Instant::now();
    while start.elapsed().as_secs() < 10 {
        let mouth = (start.elapsed().as_secs_f32() * 3.0).sin() / 2.0 + 0.5; // from 0 to 1 and back
        router.submit(face, &[mouth, 1.0, 1.0])?;
        std::thread::sleep(Duration::from_millis(16));
    }
    router.shutdown();
    Ok(())
}
```

</details>

The face does not move? [What to look at, in this order](https://blendshaperouter.jeka8833.pp.ua/guides/nothing-moves/).

## Every program gets the closest face

You can give 88 shapes, but the programs know fewer: Live Link Face and iFacialMocap have the 52 of ARKit. The rest is not thrown away: for every program the library searches the values that bring the face as near as possible to yours.

The same happens when a shape looks bad on a character and you [switch it off](https://blendshaperouter.jeka8833.pp.ua/guides/missing-shapes/#switch-a-shape-off):

| You make round lips | The shape is just off | With this library |
|:-:|:-:|:-:|
| ![A person with round lips](../../docs/images/round-you.webp) | ![A character with flat lips, orange around the mouth](../../docs/images/round-removed.webp) | ![A character with round lips](../../docs/images/round-replaced.webp) |
| | Difference: 2.7 mm | Difference: 0.4 mm |

The pictures are calculated by the library, for a character that has all other shapes. Orange: here it differs from you. The difference is an average over all points of the head.

## The numbers that you give

Every number is one movement of the face from 0 to 1. The library knows the 88 shapes of [Unified Expressions](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/unified-blendshapes), and also the eyelids, the look, the pupils and the head. You give the ones that you have.

- **Your tracker has the 52 shapes of ARKit**, as MediaPipe and iPhones do? [Here is the table](https://blendshaperouter.jeka8833.pp.ua/guides/other-trackers/). Unreal Engine then gets exactly the values that you gave.
- **Closed, not open.** `EyeClosedLeft` is 1 when the eye is closed.
- **Left is the left of the person**, not of a mirrored picture.
- **0 is not "no data".** If a device is lost, call `clear`.

[How to give a face](https://blendshaperouter.jeka8833.pp.ua/guides/input/) · [Eyes and head](https://blendshaperouter.jeka8833.pp.ua/guides/eyes-and-head/)

## More

- [All methods, settings and errors](../../agents/api.md)
- [AGENTS.md](../../AGENTS.md): everything in short, for coding agents. It is also inside of the package
- [Licence: MIT](../../LICENSE), and [the data of other projects](../../NOTICE.md) in the library and in the pictures

Unreal Engine, Warudo, VRCFaceTracking and the other programs belong to their owners. This project is not connected with them.
