import { View } from "nsh";
import { KeybindingEditor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1272 KeybindingEditor: an editor's key bindings: a find field over commands, the bindings as a table of command, keys and when, the chosen binding's keys as caps, a field for new keys, and a save key. */
export function Demo() {
  return (
    <View class="gap-6">
      <KeybindingEditor commands={sample.kb_commands} keys={sample.kb_keys} contexts={sample.kb_contexts} />
      <KeybindingEditor commands={sample.kb_commands} keys={sample.kb_keys} contexts={sample.kb_contexts} variant="ledger" />
    </View>
  );
}
