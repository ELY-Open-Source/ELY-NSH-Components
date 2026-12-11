import { View } from "nsh";
import { TollPlaza } from "ely/gov";
import { sample } from "../samples/gov";

/** 2482 TollPlaza: a toll plaza: which lanes are open, vehicles through each lane this hour in bars, and the takings so far today. */
export function Demo() {
  return (
    <View class="gap-6">
      <TollPlaza lanes={sample.toll_lanes} open={["Lane 1", "Lane 2", "Lane 4"]} vehicles={[220, 310, 0, 180, 0]} takings={48210} />
      <TollPlaza lanes={sample.toll_lanes} open={["Lane 1", "Lane 2", "Lane 4"]} vehicles={[220, 310, 0, 180, 0]} takings={48210} variant="card" />
    </View>
  );
}
