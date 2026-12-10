import { View } from "nsh";
import { PumpControl } from "ely/industry";

/** 2189 PumpControl: a pump's faceplate: whether it runs, its run hours, a power switch, and a knob for its speed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PumpControl name="P-101A" running speed={72} hours={12840} />
      <PumpControl name="P-101B" speed={0} hours={9312} variant="inverse" />
    </View>
  );
}
