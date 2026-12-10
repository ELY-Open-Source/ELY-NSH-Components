import { View } from "nsh";
import { CommandHistory } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1268 CommandHistory: commands run before: a find field, the commands as a table of command, exit code, time taken and when, and keys to copy or run again the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommandHistory commands={sample.history_commands} codes={sample.history_codes} durations={sample.history_durations} times={sample.history_times} />
      <CommandHistory commands={sample.history_commands} codes={sample.history_codes} durations={sample.history_durations} times={sample.history_times} variant="ledger" />
    </View>
  );
}
