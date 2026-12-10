import { View } from "nsh";
import { AlarmShelving } from "ely/industry";
import { sample } from "../samples/industry";

/** 2265 AlarmShelving: shelving a nuisance alarm: the alarm, how long to shelve it, why, and a key to shelve it, or the time it returns and a key to unshelve. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmShelving tag="LS-12" message={sample.shelve_message} until="" />
      <AlarmShelving tag="LS-14" message={sample.shelve_message} until="14:30" variant="solid" />
    </View>
  );
}
