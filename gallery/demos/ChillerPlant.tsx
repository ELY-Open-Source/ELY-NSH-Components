import { View } from "nsh";
import { ChillerPlant } from "ely/industry";
import { sample } from "../samples/industry";

/** 2282 ChillerPlant: the chiller plant: chilled water supply and return temperatures, plant efficiency in kilowatts per ton on an arc, and each chiller to stage on or off. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChillerPlant supply="6.7" back="12.2" efficiency={0.62} chillers={sample.chillers} states={sample.chiller_states} />
      <ChillerPlant supply="7.4" back="11.6" efficiency={0.91} chillers={sample.chillers} states={sample.chiller_states} variant="meter" />
    </View>
  );
}
