import { View } from "nsh";
import { SafetyToolkit } from "ely/travel";
import { sample } from "../samples/travel";

/** 1740 SafetyToolkit: help during a ride: an emergency key held to call, a check-in line, and the safety tools in a list. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyToolkit tools={sample.safety_tools} details={sample.safety_details} />
      <SafetyToolkit tools={sample.safety_tools} details={sample.safety_details} variant="index" />
    </View>
  );
}
