import { View } from "nsh";
import { EmergencyInfo } from "ely/travel";
import { sample } from "../samples/travel";

/** 1836 EmergencyInfo: help abroad: a large key to call each emergency service with its number, and the embassy's name, address and phone. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmergencyInfo country={sample.emergency_country} numbers={sample.emergency_numbers} embassy={sample.embassy} />
      <EmergencyInfo country={sample.emergency_country} numbers={sample.emergency_numbers} embassy={sample.embassy} variant="outline" />
    </View>
  );
}
