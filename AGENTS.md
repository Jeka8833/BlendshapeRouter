# BlendshapeRouter: instructions for coding agents

A library that takes one tracked face (Unified Expressions, up to 200 frames per second) and sends it to many programs at the same time, each in its own format: VRChat, ChilloutVR, Unreal Engine (Live Link Face),
iFacialMocap and Facemotion3D receivers such as Warudo, and the VRCFaceTracking modules MeowFace, FoxyFace and Project Babble. Written in Rust, with bindings for C#, Java and Python.
Source code: <https://github.com/Jeka8833/BlendshapeRouter>.

The library does **not** track a face, does not read a camera and does not save settings. The program gives numbers, the library sends them.

## Which file to read

| Task | File |
|---|---|
| Use the library from C#, Java, Python or Rust | `agents/csharp.md`, `agents/java.md`, `agents/python.md`, `agents/rust.md`: one complete program in steps |
| All types, methods, default values, errors, behaviour | `agents/api.md` |
| Names, order, ranges and directions of the input; ARKit or MediaPipe shapes to our input | `agents/parameters.md` |
| What the user must switch on in VRChat, Warudo, Unreal and so on; nothing moves | `agents/programs.md` |
| An own protocol or an own filter in Rust | `agents/extending.md` |
| Change this repository, build packages | `agents/development.md` |

The code in these files is compiled and run by `tools/check_agents.py` of the repository, so copy it as it is. Do not guess names: every enum value and method is in the package itself, in `tests/api/*.txt` of the repository, or in the generated
sources.

## Packages

| | Everything | Only VRChat and ChilloutVR | Only the other programs |
|---|---|---|---|
| NuGet (.NET 10) | `BlendshapeRouter` | `BlendshapeRouter.Vrcft` | `BlendshapeRouter.General` |
| PyPI (3.11+) | `blendshape-router` | `blendshape-router-vrcft` | `blendshape-router-general` |
| Maven Central (Java 8+), group `io.github.jeka8833` | `blendshape-router` | `blendshape-router-vrcft` | `blendshape-router-general` |
| crates.io (Rust 1.100+) | `blendshape-router-core` + `-vrcft` + `-general` | `blendshape-router-core` + `-vrcft` | `blendshape-router-core` + `-general` |

- Take exactly one package in a program. The small ones have the same names of types, only without the other half. For both halves take the full one, never the two small ones together.
- In Python all three are `import blendshape_router`. In C# the namespace is always `BlendshapeRouter`, in Java the package `io.github.jeka8833.blendshaperouter`.
- Python without the GIL (free-threaded, 3.14t and 3.15t) has its own wheels, `pip` takes the right one. All our tests with many threads pass there, but **stability is not guaranteed**: it is new, and Python itself still has open mistakes in it. Say so to the user before you suggest it, and take the usual Python if the program must be reliable. More: `agents/python.md`.
- Take the packages from these registries, not from the releases on GitHub. If there is no package for a system, build it from the source code.
- Platforms: Windows x64, Linux x64 and ARM64 with glibc 2.28 or newer, macOS. Windows on ARM64 only for C# and Rust; Java and Python only as x64 programs that Windows 11 emulates as a whole, not tried. 32-bit Windows and Linux (x86) only for Rust. Rust also compiles for 32-bit ARM, Android and iOS, not tried. No WebAssembly.

## The model in five words

- **Router**: one object for the whole program and for all protocols. Create it once, keep it, call `shutdown` at the end.
- **Source**: a list of parameters that one device gives, described once with `add_source`. A frame is the number of the source and one array of numbers in the same order.
- **Connection**: one receiving program. `discover_*` finds it by itself, `connect_*` needs an address. It has a number. All actions with a connection are the same for every protocol.
- **Output**: one value that a receiver gets, for example `v2/JawOpen` of an avatar. The library calculates outputs from parameters.
- **`VrchatCalculator`**: the same calculation for VRChat without network and threads, for programs that send OSC themselves. Independent of `Router`.

```
tracker -> submit(source, values) -> [filters] -> every connection: solver -> outputs -> network
```

## Rules that prevent the usual mistakes

1. **Closed, not open.** `EyeClosed*`: 0 is open, 1 is closed. If a tracker gives openness: `1 - openness`.
2. **Left and right are the person's own**, not the ones of a mirrored picture.
3. **Units.** Shapes 0 to 1. Pupils in **centimetres** (4 mm is 0.4). Rotations are quaternions x, y, z, w. Directions: `agents/parameters.md`.
4. **A number takes one place in the array, a rotation takes four.** A wrong length is an error and nothing of the frame is applied.
5. **0 is not "no data".** If a device is lost, call `clear([...])` or `clear_all()`. A rotation of four zeros is an error. Parameters that were never given count as 0.
6. **Time is monotonic**, from `now_ns` of the library, never UTC or `DateTime.Now`. Give the moment when the camera took the picture. The time must not go back from call to call, for all sources of a router together.
7. **Do not smooth or limit the frame rate yourself**, and do not repeat frames: the library filters (`set_chain`), sends only what is needed and repeats what UDP loses.
8. **`submit` returns at once**, it never waits for the network. Call it from the tracking thread. Reuse the array.
9. **Nothing is reported by itself.** Take events with `poll_events` about once per second, and the journal with `poll_log`. Errors of the network arrive there, not as exceptions of `submit`.
10. **Discovery connects only to this computer** until the program sets a connection filter that allows more.
11. **An avatar decides which outputs exist.** Do not send fixed VRChat parameters. Settings belong to one avatar: return them from the avatar
    callback, and save them in the program by `avatar_id`. Without the callback a new avatar keeps the settings of the old one.
12. **Callbacks run in a thread of the library** and must answer within 2 seconds. Do not touch the user interface in them directly.
13. **Enums that the library returns can get new values**: every `switch` needs a default branch.
14. **Compare error codes, not texts.**
15. **Free the object only when no other thread uses it** (`Dispose`, `close`). `shutdown` is safe from any thread at any moment.
16. Settings are values that cannot be changed: `with_*` returns a new one. Start with `defaults()`, not with a constructor of all fields: `config = config.with_mode(...)`.

## Names in the languages

| | Python | C# | Java |
|---|---|---|---|
| Method | `add_source` | `AddSource` | `addSource` |
| Enum value | `Parameter.JAW_OPEN` | `Parameter.JawOpen` | `Parameter.JAW_OPEN` |
| Output of VRChat `v2/JawOpen` | `Output.VRC_V2_JAW_OPEN` | `Output.VrcV2JawOpen` | `Output.VRC_V2_JAW_OPEN` |
| Free function | `now_ns()` | `BlendshapeRouterLibrary.NowNs()` | `BlendshapeRouter.nowNs()` |
| Error | `RouterErrorException`, `e.error.code` | `RouterErrorException`, `e.Error.Code` | `RouterError`, `e.code` |
| Field of a record | `event.avatar_id` | `e.AvatarId` | `e.avatarId` |

Rust has its own names in some places: `agents/rust.md`.
