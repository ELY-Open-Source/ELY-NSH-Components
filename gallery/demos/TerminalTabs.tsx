import { View } from "nsh";
import { TerminalTabs } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1266 TerminalTabs: several terminals in tabs: a tab per terminal with a key for a new one, and the shown terminal's console. */
export function Demo() {
  return (
    <View class="gap-6">
      <TerminalTabs names={sample.terminals} outputs={sample.terminal_outputs} prompt="$" />
      <TerminalTabs names={sample.terminals} outputs={sample.terminal_outputs} prompt="$" variant="bare" />
    </View>
  );
}
