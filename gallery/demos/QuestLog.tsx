import { View } from "nsh";
import { QuestLog } from "ely/game";
import { sample } from "../samples/game";

/** 2122 QuestLog: the quest log: main, side and finished quests with their counts, the quests in the chosen group, the chosen one's account, and a key to track it. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestLog groups={sample.quest_groups} quests={sample.quests} accounts={sample.quest_accounts} />
      <QuestLog groups={sample.quest_groups} quests={sample.quests} accounts={sample.quest_accounts} variant="open" />
    </View>
  );
}
