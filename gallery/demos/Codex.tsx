import { View } from "nsh";
import { Codex } from "ely/game";
import { sample } from "../samples/game";

/** 2123 Codex: the codex: a search, the categories to filter by, the entries found with the undiscovered ones hidden, and the chosen entry's picture and text. */
export function Demo() {
  return (
    <View class="gap-6">
      <Codex entries={sample.codex} kinds={[0, 0, 1, 2, 1, 2]} texts={sample.codex_texts} found={[0, 2, 3]} picture={sample.art} />
      <Codex entries={sample.codex} kinds={[0, 0, 1, 2, 1, 2]} texts={sample.codex_texts} found={[0, 1, 2, 3, 4]} variant="quiet" />
    </View>
  );
}
