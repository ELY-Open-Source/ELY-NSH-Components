import { View } from "nsh";
import { DeviceEnergyRank } from "ely/home";
import { sample } from "../samples/home";

/** 1560 DeviceEnergyRank: the devices that used the most energy this month, each a bar scaled to the top one with its kWh. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceEnergyRank names={sample.rank_names} kwh={sample.rank_kwh} />
      <DeviceEnergyRank names={sample.rank_names} kwh={sample.rank_kwh} variant="cells" />
    </View>
  );
}
