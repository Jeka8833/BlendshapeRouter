// Calculation without network, for programs that send OSC themselves. Java 8.
import io.github.jeka8833.blendshaperouter.*;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

public class Offline {
    public static void main(String[] args) {
        try (VrchatCalculator calculator = new VrchatCalculator()) {
            calculator.setAvatar(Arrays.asList(
                    new AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.FLOAT32),
                    new AvatarParameter("/tracking/face/v1", OscType.BLOB)), // the face tracking of VRChat itself: 102 bytes
                    ConnectionConfig.defaults());
            int shapes = calculator.addSource(BlendshapeRouter.unifiedExpressions());
            int eyes = calculator.addSource(Arrays.asList(Parameter.EYE_CLOSED_LEFT, Parameter.EYE_CLOSED_RIGHT));
            List<CalculatedParameter> parameters = calculator.parameters();

            float[] weights = new float[88];
            weights[BlendshapeRouter.unifiedExpressions().indexOf(Parameter.JAW_OPEN)] = 0.5f;
            long captured = BlendshapeRouter.nowNs();
            calculator.calculateAt(eyes, captured, new float[2]);
            CalculatedFrame frame = calculator.calculateAt(shapes, captured, weights);
            if (frame.timeNs != captured || frame.values.length != parameters.size()) throw new IllegalStateException();
            if (Math.abs(frame.values[0] - 0.5) > 0.05) throw new IllegalStateException("wrong value " + frame.values[0]);

            byte[] face = new byte[102];
            for (int i = 0; i < parameters.size(); i++) {
                if (parameters.get(i).valueType == OscType.BLOB) {
                    int place = parameters.get(i).output.value - Output.VRC_NATIVE_FACE_EYE_LOOK_OUT_RIGHT.value;
                    face[place] = (byte) Math.round(frame.values[i] * 255);
                }
            }
            if (Math.abs((face[36] & 255) - 128) > 8) throw new IllegalStateException("wrong JawOpen " + face[36]);

            OutputInfo info = BlendshapeRouter.outputInfo(Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT);
            if (!info.name.equals("v2/CheekPuffSuckRight") || info.minimum != -1 || info.neutral != 0
                    || !info.upper.equals(Collections.singletonList(Parameter.CHEEK_PUFF_RIGHT))
                    || !info.lower.equals(Collections.singletonList(Parameter.CHEEK_SUCK_RIGHT))) throw new IllegalStateException();
            System.out.println("java offline ok");
        }
    }
}
