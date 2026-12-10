import { View } from "nsh";
import { WaybillCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0704 WaybillCard: one waybill: its number as bars, the carrier, where it goes from and to on what service, its status lamp and a key to track it. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaybillCard number={sample.waybills[0]} carrier={sample.carriers[0]} details={sample.waybill_details} status={sample.statuses[1]} />
      <WaybillCard number={sample.waybills[1]} carrier={sample.carriers[1]} details={sample.waybill_details} status={sample.statuses[2]} variant="plate" />
    </View>
  );
}
