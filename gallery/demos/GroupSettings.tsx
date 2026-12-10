import { View } from "nsh";
import { GroupSettings } from "ely/social";
import { sample } from "../samples/social";

/** 1902 GroupSettings: a group's settings: its name, who can find and join it, what members may do, and a delete key held down to confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupSettings name={sample.group_name} privacy={0} rules={[sample.rule_items[0]]} />
      <GroupSettings name={sample.group_name} privacy={1} rules={sample.rule_items} variant="card" />
    </View>
  );
}
