import { View } from "nsh";
import { GroupRide } from "ely/travel";
import { sample } from "../samples/travel";

/** 1784 GroupRide: riding with friends on one account: who is riding and their state, keys to add a rider or unlock all, and the limit on riders. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupRide riders={sample.group_riders} statuses={sample.group_states} />
      <GroupRide riders={sample.group_riders} statuses={sample.group_states} variant="roster" />
    </View>
  );
}
