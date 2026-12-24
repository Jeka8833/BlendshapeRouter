// Calculation without network, the way VRCFaceTracking can use it.
using BlendshapeRouter;

using var calculator = new VrchatCalculator();
calculator.SetAvatar([
    new AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.Float32),
    new AvatarParameter("/tracking/face/v1", OscType.Blob), // the face tracking of VRChat itself: 102 bytes
], ConnectionConfig.Defaults());

uint shapes = calculator.AddSource(BlendshapeRouterLibrary.UnifiedExpressions()); // the order of UnifiedExpressions in VRCFT
uint eyes = calculator.AddSource([Parameter.EyeClosedLeft, Parameter.EyeClosedRight]);
CalculatedParameter[] parameters = calculator.Parameters(); // read again after SetAvatar and Configure

var weights = new float[88];
weights[Array.IndexOf(BlendshapeRouterLibrary.UnifiedExpressions(), Parameter.JawOpen)] = 0.5f;
long captured = BlendshapeRouterLibrary.NowNs();
calculator.CalculateAt(eyes, captured, [0f, 0f]);
CalculatedFrame frame = calculator.CalculateAt(shapes, captured, weights);
Console.WriteLine($"{parameters[0].Address} = {frame.Values[0]}");
if (frame.TimeNs != captured || frame.Values.Length != parameters.Length) throw new Exception("wrong result");
if (Math.Abs(frame.Values[0] - 0.5) > 0.05) throw new Exception("wrong value");

var face = new byte[102];
for (int i = 0; i < parameters.Length; i++)
{
    if (parameters[i].ValueType == OscType.Blob)
        face[parameters[i].Output - Output.VrcNativeFaceEyeLookOutRight] = (byte)MathF.Round(frame.Values[i] * 255);
}
if (Math.Abs(face[36] - 128) > 8) throw new Exception("wrong JawOpen");

OutputInfo info = BlendshapeRouterLibrary.OutputInfo(Output.VrcV2CheekPuffSuckRight);
Console.WriteLine($"{info.Name}: {info.Minimum} to {info.Maximum}, up {string.Join(", ", info.Upper)}, down {string.Join(", ", info.Lower)}");
if (info.Upper is not [Parameter.CheekPuffRight] || info.Lower is not [Parameter.CheekSuckRight]) throw new Exception("wrong halves");
Console.WriteLine("c# offline ok");
