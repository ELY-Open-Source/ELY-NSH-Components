import { View } from "nsh";
import { SmartMeterCard } from "ely/energy";
import { sample } from "../samples/energy";

/** 2375 SmartMeterCard: a smart meter: its number, the register reading, the signal strength, and a lamp while it reports. */
export function Demo() {
  return (
    <View class="gap-6">
      <SmartMeterCard meter="SM-0048211" reading="12840.6" read={sample.meter_read} bars={4} connected={true} />
      <SmartMeterCard meter="SM-0051907" reading="03311.2" read={sample.meter_read} bars={1} variant="lcd" />
    </View>
  );
}
