import { View } from "nsh";
import { DriverProfiles } from "ely/car";
import { sample } from "../samples/car";

/** 1720 DriverProfiles: who is driving: the profile in use with its seat, mirrors and drives, and a menu to switch to another. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriverProfiles names={sample.drivers} current={0} values={sample.driver_values} />
      <DriverProfiles names={sample.drivers} current={1} values={sample.driver_values} variant="hover" />
    </View>
  );
}
