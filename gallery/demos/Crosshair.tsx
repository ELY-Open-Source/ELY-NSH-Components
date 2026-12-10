import { View } from "nsh";
import { Crosshair } from "ely/game";

/** 2075 Crosshair: the aim mark as a scope field with crosshairs through the point aimed at, and how far shots spread around it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Crosshair spread={18} />
      <Crosshair spread={55} variant="grid" />
    </View>
  );
}
