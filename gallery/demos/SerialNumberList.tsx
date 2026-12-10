import { View } from "nsh";
import { SerialNumberList } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0744 SerialNumberList: serial numbers captured for a line: each scan a chip, the count against what is due on cells, a repeated serial refused with a note. */
export function Demo() {
  return (
    <View class="gap-6">
      <SerialNumberList serials={sample.serials} expected={6} />
      <SerialNumberList serials={sample.serials} expected={4} variant="ink" />
    </View>
  );
}
