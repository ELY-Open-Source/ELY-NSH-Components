import { View } from "nsh";
import { GroupTrack } from "ely/audio";
import { sample } from "../samples/audio";

/** 1289 GroupTrack: a group of tracks under one head: the group name with mute and fold keys, then a fader per member track while unfolded. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupTrack name={sample.group_name} members={sample.group_members} levels={sample.group_levels} expanded />
      <GroupTrack name={sample.group_name} members={sample.group_members} levels={sample.group_levels} variant="flush" />
    </View>
  );
}
