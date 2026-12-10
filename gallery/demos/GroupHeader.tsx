import { View } from "nsh";
import { GroupHeader } from "ely/social";
import { sample } from "../samples/social";

/** 1900 GroupHeader: the top of a group: its cover, name, public or private stamp, who is here now with the member count, and join and invite keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupHeader name={sample.group_name} cover={sample.photo} members={sample.people} statuses={[0, 1, 0, 2]} total={1240} private={false} />
      <GroupHeader name={sample.group_name} cover="" members={sample.people} statuses={[3, 0, 1, 0]} total={38} private={true} variant="roster" />
    </View>
  );
}
