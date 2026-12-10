import { View } from "nsh";
import { ScaleBar } from "ely/travel";

/** 1809 ScaleBar: the map's scale: a rule with the distance it stands for over it, in metric or imperial. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScaleBar metres={500} />
      <ScaleBar metres={1609} unit={1} variant="heavy" />
    </View>
  );
}
