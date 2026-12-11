import { View } from "nsh";
import { BikeLaneUsage } from "ely/gov";
import { sample } from "../samples/gov";

/** 2478 BikeLaneUsage: bike lane use: riders by hour on each lane, and each lane's total for the day in bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <BikeLaneUsage lanes={sample.bike_lanes} hourly={sample.lane_hourly} hours={sample.hours} />
      <BikeLaneUsage lanes={sample.bike_lanes} hourly={sample.lane_hourly} hours={sample.hours} variant="area" />
    </View>
  );
}
