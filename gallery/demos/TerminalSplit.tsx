import { View } from "nsh";
import { TerminalSplit } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1267 TerminalSplit: two terminals side by side or stacked: a switch between the two layouts, and each terminal under its title. */
export function Demo() {
  return (
    <View class="gap-6">
      <TerminalSplit titles={sample.split_titles} first={sample.server_output} second={sample.test_output} prompt="$" />
      <TerminalSplit titles={sample.split_titles} first={sample.server_output} second={sample.test_output} prompt="$" variant="bare" />
    </View>
  );
}
