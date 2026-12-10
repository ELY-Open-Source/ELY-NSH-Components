import { View } from "nsh";
import { BatteryMediaStatus } from "ely/video";

/** 1456 BatteryMediaStatus: power and space: the battery with its charge, the card's fill, and the recording time left. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryMediaStatus charge={0.64} used={38} left="1 h 05 min" />
      <BatteryMediaStatus charge={0.12} charging used={91} left="6 min" variant="bar" />
    </View>
  );
}
