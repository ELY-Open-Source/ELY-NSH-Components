import { View } from "nsh";
import { CarWindowControls } from "ely/car";

/** 1677 CarWindowControls: the four windows, a tall slider each for how far it is open, and keys to close or vent all. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarWindowControls open={[0, 20, 0, 0]} />
      <CarWindowControls open={[100, 100, 40, 40]} variant="primary" />
    </View>
  );
}
