# blendshape-router-core

The common part of [BlendshapeRouter](https://github.com/Jeka8833/BlendshapeRouter#readme), a library that takes one tracked face and sends it to many programs at the same time: the input, the filters, the search for the closest face, and the `Router` with its threads. It knows no protocol, so take one of these with it:

- [blendshape-router-vrcft](https://crates.io/crates/blendshape-router-vrcft): VRChat and ChilloutVR
- [blendshape-router-general](https://crates.io/crates/blendshape-router-general): Unreal Engine, Warudo and similar programs, VRCFaceTracking

![Your numbers go through the filters. Then for every program by itself: the closest face, its own numbers, the network.](../../docs/images/frame.svg)

Alone it is enough for an [own protocol or an own filter](../../agents/extending.md).

- [Documentation with pictures](https://blendshaperouter.jeka8833.pp.ua/start/introduction/)
- [Rust in short](../../agents/rust.md)

## Licence

[MIT](LICENSE). The crate contains data that was calculated from a face of ICT-FaceKit and a tongue of NVIDIA Audio2Face-3D. [NOTICE.md](NOTICE.md) names them, their licences are in the folder [licenses](licenses).
