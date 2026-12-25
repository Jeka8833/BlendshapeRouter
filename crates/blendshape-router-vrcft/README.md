# BlendshapeRouter for VRChat and ChilloutVR

Moves the face of an avatar in VRChat and ChilloutVR. You give the numbers of your tracker, the library finds the game, learns what the avatar can show, and sends the closest face. For C#, Java, Python and Rust.

This is the small package: only the two games. The [full one](https://github.com/Jeka8833/BlendshapeRouter#readme) also sends to Unreal Engine, Warudo and other programs. The code is the same, so you can change later. Take only one of them.

**[Documentation](https://blendshaperouter.jeka8833.pp.ua/programs/vrchat/)** · [All shapes with pictures](https://blendshaperouter.jeka8833.pp.ua/reference/shapes/) · [Releases](https://github.com/Jeka8833/BlendshapeRouter/releases) · [Questions and bugs](https://github.com/Jeka8833/BlendshapeRouter/issues)

![1. BlendshapeRouter finds the game by itself. 2. It learns which parameters the avatar has. 3. It sends the closest face for these parameters.](../../docs/images/vrchat.svg)

**Platforms:** 64-bit Windows, Linux and macOS. 32-bit systems only with Rust. [Table of all platforms](../../README.md#platforms)

## Every avatar is different

One avatar has a hundred parameters for the face, another one only five. If you send every number by itself, a part of your face is lost. This avatar has 16 parameters, and none of them wrinkles the nose:

| You are angry | Every number by itself | With this library |
|:-:|:-:|:-:|
| ![An angry person](../../docs/images/angry-you.webp) | ![An avatar with a calm face, the nose and the cheeks are orange](../../docs/images/angry-formulas.webp) | ![An avatar that shows its teeth, with only a little orange](../../docs/images/angry-library.webp) |
| | The nose is missing, so nothing happens there | The upper lip goes up instead |
| | Difference: 2.9 mm | Difference: 1.2 mm |

The pictures are calculated by the library. Orange: here the avatar differs from you. The difference is an average over all points of the head. [How this works](https://blendshaperouter.jeka8833.pp.ua/guides/missing-shapes/)

## What works

- **Avatars made for VRCFaceTracking**, with parameters such as `v2/JawOpen` or `FT/v2/JawOpen`. Also with numbers that are divided into switches: `v2/JawOpen1`, `v2/JawOpen2`, `v2/JawOpen4`.
- **The eye and face tracking of VRChat itself.**
- **A game that starts later, a new avatar, a restart of the game.** The library notices it by itself.
- **All other parameters**: put on a hat or read a switch [over the same connection](https://blendshaperouter.jeka8833.pp.ua/guides/vrchat-parameters/).
- **Shapes that look bad on an avatar** can be [switched off](https://blendshaperouter.jeka8833.pp.ua/guides/missing-shapes/#switch-a-shape-off), others imitate them.

## Move an avatar

1. In VRChat open the round menu, **Options**, **OSC**, and switch it on. In ChilloutVR: **Settings**, **OSC**.
2. Put on an avatar with face tracking. Close VRCFaceTracking: with two senders the face jumps.
3. Run this program. No tracker is needed, for ten seconds the avatar smiles and moves its mouth:

<details open>
<summary><b>C#</b></summary>

.NET 10:

```sh
dotnet add package BlendshapeRouter.Vrcft
```

```csharp
using System.Diagnostics;
using BlendshapeRouter;

using var router = new Router(); // one for the whole program
router.DiscoverVrchat(VrchatOptions.Defaults());

// What you give, in this order
uint face = router.AddSource([Parameter.JawOpen, Parameter.MouthCornerPullLeft, Parameter.MouthCornerPullRight]);

var clock = Stopwatch.StartNew();
while (clock.Elapsed.TotalSeconds < 10)
{
    float mouth = MathF.Sin((float)clock.Elapsed.TotalSeconds * 3) / 2 + 0.5f; // from 0 to 1 and back
    router.Submit(face, [mouth, 1, 1]);
    // What has happened: a game was found, the avatar has changed
    foreach (Event e in router.PollEvents(100)) Console.WriteLine($"{e.Kind} {e.Name} {e.Message}");
    Thread.Sleep(16);
}
router.Shutdown();
```

</details>

<details>
<summary><b>Java</b></summary>

Java 8 or newer. It is in Maven Central, the native libraries are inside. For Gradle:

```kotlin
implementation("io.github.jeka8833:blendshape-router-vrcft:0.1.1")
```

```java
import io.github.jeka8833.blendshaperouter.*;
import java.util.Arrays;

public class FirstFace {
    public static void main(String[] args) throws InterruptedException {
        Router router = new Router(); // one for the whole program
        router.discoverVrchat(VrchatOptions.defaults());

        // What you give, in this order
        int face = router.addSource(Arrays.asList(
                Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT));

        long start = System.nanoTime();
        for (double time = 0; time < 10; time = (System.nanoTime() - start) / 1e9) {
            float mouth = (float) (Math.sin(time * 3) / 2 + 0.5); // from 0 to 1 and back
            router.submit(face, new float[]{mouth, 1, 1});
            // What has happened: a game was found, the avatar has changed
            for (Event e : router.pollEvents(100)) System.out.println(e.kind + " " + e.name + " " + e.message);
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
pip install blendshape-router-vrcft
```

```python
import math
import time

from blendshape_router import *

router = Router()  # one for the whole program
router.discover_vrchat(VrchatOptions.defaults())

# What you give, in this order
face = router.add_source([Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT])

start = time.monotonic()
while (now := time.monotonic() - start) < 10:
    mouth = math.sin(now * 3) / 2 + 0.5  # from 0 to 1 and back
    router.submit(face, [mouth, 1.0, 1.0])
    for event in router.poll_events(100):  # what has happened: a game was found, the avatar has changed
        print(event.kind.name, event.name, event.message)
    time.sleep(1 / 60)

router.shutdown()
```

</details>

<details>
<summary><b>Rust</b></summary>

Rust 1.100 or newer:

```sh
cargo add blendshape-router-core blendshape-router-vrcft
```

```rust
use blendshape_router_core::*;
use blendshape_router_vrcft::*;
use std::time::{Duration, Instant};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let router = Router::new(); // one for the whole program
    discover_vrchat(&router, VrchatOptions::new())?;

    // What you give, in this order
    let face = router.add_source(&[Parameter::JawOpen, Parameter::MouthCornerPullLeft, Parameter::MouthCornerPullRight])?;

    let start = Instant::now();
    while start.elapsed().as_secs() < 10 {
        let mouth = (start.elapsed().as_secs_f32() * 3.0).sin() / 2.0 + 0.5; // from 0 to 1 and back
        router.submit(face, &[mouth, 1.0, 1.0])?;
        // What has happened: a game was found, the avatar has changed
        for event in router.poll_events(100) {
            println!("{:?} {} {}", event.kind, event.name, event.message);
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    router.shutdown();
    Ok(())
}
```

</details>

The avatar does not move? [What to look at, in this order](https://blendshaperouter.jeka8833.pp.ua/guides/nothing-moves/).

## Only the numbers, without network

Your program already talks to VRChat? Then take only the calculation. You give the list of parameters of the avatar and a face, and get a number for every parameter.

![Your numbers go into VrchatCalculator. It gives the numbers for the avatar, and your own OSC code sends them.](../../docs/images/calculator.svg)

<details open>
<summary><b>C#</b></summary>

```csharp
using BlendshapeRouter;

using var calculator = new VrchatCalculator();
calculator.SetAvatar([new AvatarParameter("/avatar/parameters/v2/JawOpen", OscType.Float32)], ConnectionConfig.Defaults());

uint shapes = calculator.AddSource([Parameter.JawOpen]);
CalculatedParameter[] parameters = calculator.Parameters(); // read it again after SetAvatar and Configure
CalculatedFrame frame = calculator.Calculate(shapes, [0.5f]);
for (int i = 0; i < parameters.Length; i++) Console.WriteLine($"{parameters[i].Address} = {frame.Values[i]}");
```

</details>

<details>
<summary><b>Java</b></summary>

```java
import io.github.jeka8833.blendshaperouter.*;
import java.util.Collections;
import java.util.List;

public class OnlyNumbers {
    public static void main(String[] args) {
        VrchatCalculator calculator = new VrchatCalculator();
        calculator.setAvatar(Collections.singletonList(
                new AvatarParameter("/avatar/parameters/v2/JawOpen", OscType.FLOAT32)), ConnectionConfig.defaults());

        int shapes = calculator.addSource(Collections.singletonList(Parameter.JAW_OPEN));
        List<CalculatedParameter> parameters = calculator.parameters(); // read it again after setAvatar and configure
        CalculatedFrame frame = calculator.calculate(shapes, new float[]{0.5f});
        for (int i = 0; i < parameters.size(); i++) System.out.println(parameters.get(i).address + " = " + frame.values[i]);
        calculator.close();
    }
}
```

</details>

<details>
<summary><b>Python</b></summary>

```python
from blendshape_router import *

calculator = VrchatCalculator()
calculator.set_avatar([AvatarParameter("/avatar/parameters/v2/JawOpen", OscType.FLOAT32)], ConnectionConfig.defaults())

shapes = calculator.add_source([Parameter.JAW_OPEN])
frame = calculator.calculate(shapes, [0.5])
for parameter, value in zip(calculator.parameters(), frame.values):  # read `parameters` again after set_avatar and configure
    print(parameter.address, "=", value)
```

</details>

<details>
<summary><b>Rust</b></summary>

With `default-features = false` the crate has only this part, and no dependencies for the network.

```rust
use blendshape_router_core::*;
use blendshape_router_vrcft::*;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let calculator = VrchatCalculator::new();
    let jaw = AvatarParameter { address: "/avatar/parameters/v2/JawOpen".into(), value_type: OscType::Float32 };
    calculator.set_avatar(&[jaw], ConnectionConfig::new())?;

    let shapes = calculator.add_source(&[Parameter::JawOpen])?;
    let frame = calculator.calculate(shapes, &[0.5])?;
    for (parameter, value) in calculator.parameters().iter().zip(&frame.values) {
        println!("{} = {value}", parameter.address);
    }
    Ok(())
}
```

</details>

## The numbers that you give

Every number is one movement of the face from 0 to 1. The library knows the 88 shapes of [Unified Expressions](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/unified-blendshapes) in the order of VRCFaceTracking, and also the eyelids, the look, the pupils and the head. You give the ones that you have.

- **Closed, not open.** `EyeClosedLeft` is 1 when the eye is closed. From VRCFaceTracking: `1 - Openness`.
- **Left is the left of the person**, not of a mirrored picture.
- **0 is not "no data".** If a device is lost, call `clear`.

[How to give a face](https://blendshaperouter.jeka8833.pp.ua/guides/input/) · [From ARKit, MediaPipe and VRCFaceTracking](https://blendshaperouter.jeka8833.pp.ua/guides/other-trackers/)

## More

- [All methods, settings and errors](../../agents/api.md)
- [AGENTS.md](../../AGENTS.md): everything in short, for coding agents. It is also inside of the package
- [Licence: MIT](../../LICENSE), and [the data of other projects](../../NOTICE.md) in the library and in the pictures

VRChat and ChilloutVR belong to their owners. This project is not connected with them.
