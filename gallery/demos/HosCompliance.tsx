import { View } from "nsh";
import { HosCompliance } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0773 HosCompliance: a driver's hours of service: driving, duty and weekly hours left as lamp bars, the time to the next required break counting down, a violation called out. */
export function Demo() {
  return (
    <View class="gap-6">
      <HosCompliance driver={sample.drivers[0]} left={[3.5, 6, 41]} limits={[9, 13, 56]} breakAt={Date.now() + 95 * 60e3} violation="" />
      <HosCompliance driver={sample.drivers[1]} left={[0, 1.5, 8]} limits={[9, 13, 56]} breakAt={Date.now()} violation={sample.violation} variant="dot" />
    </View>
  );
}
