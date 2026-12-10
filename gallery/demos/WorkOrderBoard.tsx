import { View } from "nsh";
import { WorkOrderBoard } from "ely/industry";
import { sample } from "../samples/industry";

/** 2224 WorkOrderBoard: work orders on a board: released, running, held and done as columns, each order a card to move along. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkOrderBoard cards={sample.orders} lanes={[0, 0, 1, 1, 2, 3, 3]} />
      <WorkOrderBoard cards={sample.orders} lanes={[0, 1, 1, 2, 3, 3, 3]} variant="lanes" />
    </View>
  );
}
