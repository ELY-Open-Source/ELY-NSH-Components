import { View } from "nsh";
import { GridSingleLine } from "ely/energy";
import { sample } from "../samples/energy";

/** 2299 GridSingleLine: the single-line diagram: the buses patched on a board, a link drawn between two of them, and each bus with its voltage. */
export function Demo() {
  return (
    <View class="gap-6">
      <GridSingleLine buses={sample.buses} voltages={sample.bus_voltages} />
      <GridSingleLine buses={sample.buses} voltages={sample.bus_voltages} variant="blueprint" />
    </View>
  );
}
