import { View } from "nsh";
import { FocusPeaking } from "ely/video";

/** 1451 FocusPeaking: focus peaking: a switch to show it, the color of the edges, and how keen it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <FocusPeaking checked color={2} />
      <FocusPeaking color={4} variant="dot" />
    </View>
  );
}
