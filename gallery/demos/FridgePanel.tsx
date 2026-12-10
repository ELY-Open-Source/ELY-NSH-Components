import { View } from "nsh";
import { FridgePanel } from "ely/home";

/** 1517 FridgePanel: the fridge: the fridge and freezer set points to scrub, a lamp when a door is left open, and a chip for fast freeze. */
export function Demo() {
  return (
    <View class="gap-6">
      <FridgePanel fridge={4} freezer={-18} />
      <FridgePanel fridge={3} freezer={-20} open variant="accent" />
    </View>
  );
}
