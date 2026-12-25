# The receiving programs

What the user has to switch on, and what the code has to do. "Tried" means in the real program.

| Program | Method | Tried |
|---|---|---|
| VRChat, ChilloutVR | `discover_vrchat` | yes |
| Warudo and other iFacialMocap receivers | `connect_ifacialmocap` on the same computer, `discover_ifacialmocap` on another one | Warudo 0.15.1 |
| Unreal Engine, Live Link Face | `connect_livelink("<ip>:11111")` | Unreal Engine 5.8 with a MetaHuman |
| VRCFaceTracking with the module MeowFace | `discover_meowface` | only the code of the module |
| VRCFaceTracking with the module FoxyFace | `discover_foxyface` | only the code of the module |
| VRCFaceTracking with a module of Project Babble | `connect_babble("127.0.0.1:8888")` | no, only the packets |

**On another computer**: discovery connects only to this computer until a connection filter allows more. The firewall of the receiver must let the port through.

## VRChat

- The user: round menu, Options, OSC, Enabled. For avatars with the eye or face tracking of VRChat itself also in the settings, "Tracking & IK": "Disable Eye Look Tracking", "Disable Eye Lid Tracking" and "Disable Face Tracking" off.
- The avatar needs parameters for face tracking of VRCFaceTracking (`v2/JawOpen`, with anything in front: `FT/v2/JawOpen`), or the face tracking of VRChat itself. The library finds out which.
- Wait for `AvatarChanged` before using `outputs(connection)`.
- `v2/Head/Yaw`, `Pitch`, `Roll`: 1 is 90 degrees to the own right, down, and a tilt to the own left; `v2/Head/PosX`, `PosY`, `PosZ`: 1 is half a metre. Avatars such as DeskyMode expect this.
- VRChat on Windows answers questions about the avatar only to programs on its own computer.
- Two programs that send the same parameters, for example VRCFaceTracking at the same time, make the face jump. Only one may run.

## ChilloutVR

- The user: Settings, OSC, it is off by default. The face tracking of the game itself works only while its component on the avatar is on, usually a switch of the avatar.
- The same `discover_vrchat`, the same outputs. `event.name` begins with `ChilloutVR`.
- VRChat and ChilloutVR both want the port 9000, the second one starts without OSC and says so only in its log. ChilloutVR can be started with `--osc-listener-port=9010`, the library learns the port from the game.

## Warudo and other iFacialMocap receivers

```python
router.connect_ifacialmocap("127.0.0.1:49983", IfacialmocapOptions.defaults().with_facemotion3d(False))
```

- `facemotion3d` chooses between two ways to write numbers. Warudo needs `False`; with the default `True` its head moves and the face stands still. Discovery finds it out by itself, also for a connection that was opened by its address.
- On the same computer use the address: the receiver and the discovery need the same port 49983. If it is taken, `discover_ifacialmocap` fails with `Network`.
- On another computer: `discover_ifacialmocap`, a connection filter, and in the receiver the IP address of the computer with the tracker, where it asks for the iPhone.
- Warudo brings the character back to the middle some seconds after the head was moved to the side. That is Warudo.

## Unreal Engine

```python
router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults().with_subject("MyFace"))
```

- The user: the plugin "Apple ARKit Face Support" (MetaHuman projects have it), then a restart. The editor listens on 11111 by itself. The face appears in the window "Live Link" under the name of the subject. For a MetaHuman choose this
  subject with the blueprint `ABP_MH_LiveLink`.
- Every program needs its own subject, two senders with one name make the face jump. The subject and the device ID can have 1016 bytes together.
- Angles are radians. Head: a turn to the own left, up and a tilt to the own right are positive. Eyes: right and down.
- The head moves but not the face: the head of the MetaHuman has no DNA asset, then nothing moves it.

## MeowFace, FoxyFace, Project Babble

The modules of VRCFaceTracking for MeowFace and FoxyFace announce themselves, the order of the start does not matter, and the connection goes on after a restart of VRCFaceTracking. FoxyFace takes all 88 shapes, MeowFace fewer. Babble sends the messages of
both versions, the older module `VRCFT-Babble` knows only the mouth.

## Nothing moves: what to look at, in this order

1. `poll_events` and `poll_log`: `Denied` means the connection filter or a program on another computer, `Failed` has a reason.
2. `connections()`: no connection means that nothing was found; `Preparing` means that the avatar is not known yet.
3. `outputs(connection)` empty: the avatar has no face tracking.
4. `diagnostics(connection)`: `frames` does not grow: `submit` is not called or gives an error. `packets` grows: the data leaves, look at the receiver.
5. `start_test(connection, output)`: moves the face without the tracker. If this works, the input is wrong, see `agents/parameters.md`.
6. The wrong side or direction: compare with the table of axes in `agents/parameters.md` before you change a sign.
