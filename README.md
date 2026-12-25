# BlendshapeRouter

<!-- only GitHub -->
<img align="right" width="30%" src="docs/images/hero.webp" alt="A smiling face. One half is a person, the other half is an avatar.">
<!-- /only GitHub -->

**One face. Every avatar.**

A library that takes the face from your tracker and sends it to VRChat, Unreal Engine, Warudo and other programs at the same time, each in its own form. For C#, Java, Python and Rust, on Windows, Linux and macOS.

**[Documentation](https://blendshaperouter.jeka8833.pp.ua/start/introduction/)** · [All shapes with pictures](https://blendshaperouter.jeka8833.pp.ua/reference/shapes/) · [Releases](https://github.com/Jeka8833/BlendshapeRouter/releases) · [Questions and bugs](https://github.com/Jeka8833/BlendshapeRouter/issues)

**It is for you** if you write a program that knows a face and should move avatars. **It is not a ready program**: it has no window, does not open a camera and does not find a face in a picture.

![A webcam, a VR headset or an iPhone gives numbers to BlendshapeRouter in your program. It sends them to VRChat and ChilloutVR, Unreal Engine, Warudo and similar programs, and VRCFaceTracking.](docs/images/overview.svg)

## The avatar cannot smile? The library finds another way

An avatar rarely has all the shapes of a face. The library looks for the face that is closest to yours and builds it from the shapes that are there.

| You smile | An avatar without a smile | The same avatar with this library |
|:-:|:-:|:-:|
| ![A smiling person](docs/images/smile-you.webp) | ![An avatar with a calm mouth, orange around it](docs/images/smile-removed.webp) | ![An avatar that smiles, with only a little orange](docs/images/smile-replaced.webp) |
| | Orange: here it differs from you | Other shapes make the smile |

The pictures are calculated by the library. [How this works](https://blendshaperouter.jeka8833.pp.ua/guides/missing-shapes/)

## What it does for you

- **Finds games by itself.** Start VRChat before or after your program, change the avatar: the library notices it and goes on.
- **Never stops your program.** Giving a frame returns at once. Every receiver has its own thread, a slow one does not hold up the others.
- **Filters are included**: for values that tremble, a mouth that never closes, a head that never looks straight.
- **Several devices together**: the face from a camera, the eyes from a headset.
- **Sends only what is needed**, and repeats what can get lost on the way.
- **Stays on your computer.** By itself it connects only to programs here, until you allow more.

## Which programs

| Program | How the library finds it | Tried with |
|---|---|---|
| VRChat, ChilloutVR | By itself | both games |
| Unreal Engine (Live Link Face) | You give the address | Unreal Engine 5.8, a MetaHuman |
| Warudo and others that understand iFacialMocap or Facemotion3D | You give the address, on another computer also by itself | Warudo 0.15.1 |
| VRCFaceTracking with the module MeowFace or FoxyFace | By itself | not in the real program yet |
| VRCFaceTracking with a module of Project Babble | You give the address | not in the real program yet |

[What to switch on in every program](https://blendshaperouter.jeka8833.pp.ua/programs/overview/). Send to VRChat or to VRCFaceTracking, not to both: they would move the same avatar.

## Your first face

No tracker is needed. For ten seconds this program smiles and moves the mouth of your avatar in VRChat and of a face in Unreal Engine. In VRChat switch on OSC first: round menu, **Options**, **OSC**.

<details open>
<summary><b>C#</b></summary>

.NET 10:

```sh
dotnet add package BlendshapeRouter
```

```csharp
using System.Diagnostics;
using BlendshapeRouter;

using var router = new Router(); // one for the whole program

// Where to
router.DiscoverVrchat(VrchatOptions.Defaults());
router.ConnectLivelink("127.0.0.1:11111", LivelinkOptions.Defaults());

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
implementation("io.github.jeka8833:blendshape-router:0.1.1")
```

```java
import io.github.jeka8833.blendshaperouter.*;
import java.util.Arrays;

public class FirstFace {
    public static void main(String[] args) throws InterruptedException {
        Router router = new Router(); // one for the whole program

        // Where to
        router.discoverVrchat(VrchatOptions.defaults());
        router.connectLivelink("127.0.0.1:11111", LivelinkOptions.defaults());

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
pip install blendshape-router
```

```python
import math
import time

from blendshape_router import *

router = Router()  # one for the whole program

# Where to
router.discover_vrchat(VrchatOptions.defaults())
router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults())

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
cargo add blendshape-router-core blendshape-router-vrcft blendshape-router-general
```

```rust
use blendshape_router_core::*;
use blendshape_router_general::*;
use blendshape_router_vrcft::*;
use std::time::{Duration, Instant};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let router = Router::new(); // one for the whole program

    // Where to
    discover_vrchat(&router, VrchatOptions::new())?;
    connect_livelink(&router, "127.0.0.1:11111".parse()?, LivelinkOptions::new())?;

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

All files are also in the [releases](https://github.com/Jeka8833/BlendshapeRouter/releases). No release yet, or no package for your computer? [Build it from the source code](agents/development.md#commands). The avatar does not move? [What to look at, in this order](https://blendshaperouter.jeka8833.pp.ua/guides/nothing-moves/).

## The numbers that you give

A face is a list of numbers. Every number is one movement, a **shape**: 0 means that nothing happens, 1 is the whole movement.

| A calm face | Half open | And a smile | The left eye |
|:-:|:-:|:-:|:-:|
| ![A calm face](docs/images/face-calm.webp) | ![The mouth is half open](docs/images/face-jaw-half.webp) | ![The mouth is half open and smiles](docs/images/face-jaw-and-smile.webp) | ![The left eye of the person is closed](docs/images/face-left-eye.webp) |

The same in numbers: all shapes are 0. `JawOpen` is 0.5. `MouthCornerPullLeft` and `MouthCornerPullRight` are 1 too, shapes add up. Only `EyeClosedLeft` is 1.

The library knows the 88 shapes of [Unified Expressions](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/unified-blendshapes), and also the eyelids, the look, the pupils and the head. You give the ones that you have. Your tracker has the 52 shapes of ARKit, as MediaPipe and iPhones do? [Here is the table](https://blendshaperouter.jeka8833.pp.ua/guides/other-trackers/).

Four things that go wrong most often:

- **Closed, not open.** `EyeClosedLeft` is 1 when the eye is closed.
- **Left is the left of the person**, not of a mirrored picture.
- **0 is not "no data".** If a device is lost, call `clear`.
- **Do not smooth the numbers yourself** and do not limit the frame rate. The library has filters, and it sends only what a program needs.

## How it works

![Your numbers go through the filters. Then for every program by itself: the closest face, its own numbers, the network.](docs/images/frame.svg)

The library has a 3D model of a head inside and knows how each shape moves the skin. For every frame and every program it searches the values that bring the face as near as possible to yours. [Step by step, with pictures](https://blendshaperouter.jeka8833.pp.ua/start/how-it-works/)

## Packages

| You need | C# | Java, Python | Rust |
|---|---|---|---|
| Everything | `BlendshapeRouter` | `blendshape-router` | both crates |
| [Only VRChat and ChilloutVR](crates/blendshape-router-vrcft/README.md) | `BlendshapeRouter.Vrcft` | `blendshape-router-vrcft` | `blendshape-router-vrcft` |
| [Only the other programs](crates/blendshape-router-general/README.md) | `BlendshapeRouter.General` | `blendshape-router-general` | `blendshape-router-general` |

Take exactly **one**, the code stays the same. For both halves take the full package, not the two small ones together.

## Platforms

| | C# | Java | Python | Rust |
|---|:-:|:-:|:-:|:-:|
| Windows x64 | ✅ | ✅ | ✅ | ✅ |
| Windows ARM64 | ✅ | ❌ 🔄 | ❌ 🔄 | ✅ |
| Linux x64 and ARM64 | ✅ | ✅ | ✅ | ✅ |
| macOS, Intel and Apple silicon | ✅ | ✅ | ✅ | ✅ |
| **32-bit** Windows and Linux (x86) | ❌ | ❌ | ❌ | ✅ |
| 32-bit ARM, Android, iOS | ❌ | ❌ | ❌ | ⚠️ |
| Browser (WebAssembly) | ❌ | ❌ | ❌ | ❌ |

✅ works · ⚠️ compiles, but nobody has tried it · ❌ not supported · 🔄 only with emulation

🔄 The library does not work in an ARM64 version of Java or Python. It can work only if Windows 11 emulates the **whole program**: install the x64 version of Java or Python, then Windows does it by itself. Nobody has tried this yet.

The packages for Linux need glibc 2.28 or newer, so not Alpine.

## Read more

- [Website](https://blendshaperouter.jeka8833.pp.ua/): guides with pictures, for people
- [examples](examples): complete programs in all four languages
- [agents/api.md](agents/api.md): all methods, settings, default values and errors
- [agents/extending.md](agents/extending.md): an own protocol or an own filter in Rust
- [agents/development.md](agents/development.md): work on the library itself
- [AGENTS.md](AGENTS.md): everything in short, for coding agents. It is also inside of every package

## Licence

[MIT](LICENSE), also for closed programs. The library contains data of other projects, and the pictures show it: the face comes from ICT-FaceKit, the tongue from NVIDIA Audio2Face-3D. [NOTICE.md](NOTICE.md) names all of them.

VRChat, ChilloutVR, Unreal Engine, Warudo and the other programs belong to their owners. This project is not connected with them.
