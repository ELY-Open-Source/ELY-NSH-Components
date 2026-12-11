import { View } from "nsh";
import { MudLog } from "ely/energy";
import { sample } from "../samples/energy";

/** 2398 MudLog: the mud log: total gas down the hole, and each depth interval with its rock, gas and shows, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <MudLog gas={[12, 18, 44, 96, 61, 23]} intervals={sample.mud_intervals} />
      <MudLog gas={[12, 18, 44, 96, 61, 23]} intervals={sample.mud_intervals} variant="outline" />
    </View>
  );
}
