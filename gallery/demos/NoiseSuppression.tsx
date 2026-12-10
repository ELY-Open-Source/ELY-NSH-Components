import { View } from "nsh";
import { NoiseSuppression } from "ely/social";

/** 1936 NoiseSuppression: the noise filter on your microphone: a switch, how hard it works, and lamps for the noise taken out. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoiseSuppression checked={true} level={2} removed={0.45} />
      <NoiseSuppression checked={false} level={0} removed={0.45} variant="dot" />
    </View>
  );
}
