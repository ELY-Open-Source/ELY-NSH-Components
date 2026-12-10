import { View } from "nsh";
import { LabSampleEntry } from "ely/industry";

/** 2296 LabSampleEntry: entering a lab result: the sample's ID, when it was taken, its pH and solids, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabSampleEntry point="Reactor R-2 outlet" />
      <LabSampleEntry point="Effluent pit" variant="bare" />
    </View>
  );
}
