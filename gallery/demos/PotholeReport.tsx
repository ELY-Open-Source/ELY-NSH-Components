import { View } from "nsh";
import { PotholeReport } from "ely/gov";

/** 2512 PotholeReport: reporting a pothole: photos dropped in, where it is, how big it is, a note, and a send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PotholeReport />
      <PotholeReport variant="strip" />
    </View>
  );
}
