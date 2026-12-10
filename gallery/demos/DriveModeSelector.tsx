import { View } from "nsh";
import { DriveModeSelector } from "ely/car";

/** 1683 DriveModeSelector: the drive modes as cards, each with what it does, and a radar of how the chosen one sets the car. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriveModeSelector value={1} />
      <DriveModeSelector value={2} variant="outline" />
    </View>
  );
}
