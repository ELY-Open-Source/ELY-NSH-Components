import { View } from "nsh";
import { DispatchBoard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0760 DispatchBoard: loads on a board from unassigned to delivered, moved between columns by key, with a status bar counting each column. */
export function Demo() {
  return (
    <View class="gap-6">
      <DispatchBoard loads={sample.loads} lanes={[0, 0, 1, 2, 2, 3]} />
      <DispatchBoard loads={sample.loads} lanes={[0, 0, 1, 2, 2, 3]} variant="lanes" />
    </View>
  );
}
