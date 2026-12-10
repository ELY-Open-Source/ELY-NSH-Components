import { View } from "nsh";
import { QuestFlowEditor } from "ely/game";
import { sample } from "../samples/game";

/** 2174 QuestFlowEditor: a quest's flow: its stages along a rail, the objectives of each with their reward edited in place, and keys to add a stage or test the quest. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestFlowEditor stages={sample.quest_steps} notes={sample.stage_notes} rows={sample.objectives} current={1} />
      <QuestFlowEditor stages={sample.quest_steps} notes={sample.stage_notes} rows={sample.objectives} current={0} variant="sheet" />
    </View>
  );
}
