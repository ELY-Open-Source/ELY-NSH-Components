import { View } from "nsh";
import { LevelIndicator } from "ely/video";

/** 1454 LevelIndicator: the camera's level: the roll on a gauge, the pitch as a readout, and a key to set level here. */
export function Demo() {
  return (
    <View class="gap-6">
      <LevelIndicator roll={1.5} pitch={-3.2} />
      <LevelIndicator roll={-12} pitch={0.4} variant="ink" />
    </View>
  );
}
