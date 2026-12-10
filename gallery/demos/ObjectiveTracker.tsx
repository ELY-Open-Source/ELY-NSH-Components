import { View } from "nsh";
import { ObjectiveTracker } from "ely/game";
import { sample } from "../samples/game";

/** 2078 ObjectiveTracker: the quest being tracked: its name, its steps on a track with the done ones filled, how many are done, and a key to pin it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ObjectiveTracker quest={sample.quests[0]} steps={sample.quest_steps} done={1} pinned />
      <ObjectiveTracker quest={sample.quests[1]} steps={sample.quest_steps} done={3} variant="numbered" />
    </View>
  );
}
