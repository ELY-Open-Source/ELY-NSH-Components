import { View } from "nsh";
import { KanbanCards } from "ely/industry";
import { sample } from "../samples/industry";

/** 2240 KanbanCards: kanban cards for pull: each part's card with its bin quantity, how many bins stand empty, and a card to pull. */
export function Demo() {
  return (
    <View class="gap-6">
      <KanbanCards parts={sample.kanban_parts} bins={sample.kanban_bins} empty={2} />
      <KanbanCards parts={sample.kanban_parts} bins={sample.kanban_bins} empty={0} variant="masonry" />
    </View>
  );
}
