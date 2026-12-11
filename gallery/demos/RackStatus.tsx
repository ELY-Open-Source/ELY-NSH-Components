import { View } from "nsh";
import { RackStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2341 RackStatus: the battery racks: each rack's state lamp, its charge on a bar, and a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RackStatus racks={sample.racks} states={[0, 0, 2, 1, 3]} charge={[61, 60, 63, 59, 0]} />
      <RackStatus racks={sample.racks} states={[0, 0, 0, 2, 0]} charge={[88, 87, 89, 91, 86]} variant="cells" />
    </View>
  );
}
