import { View } from "nsh";
import { DriveModeIndicator } from "ely/car";

/** 1628 DriveModeIndicator: the drive mode in use, its name scrolling across a dot matrix. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriveModeIndicator mode={1} />
      <DriveModeIndicator mode={2} variant="paper" />
    </View>
  );
}
