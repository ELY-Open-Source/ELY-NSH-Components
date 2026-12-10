import { View } from "nsh";
import { OutlinePanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1258 OutlinePanel: the symbols in a file: chips to keep some kinds, and the symbols in file order with their kind and line. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutlinePanel symbols={sample.symbols} kinds={sample.symbol_kinds} lines={sample.symbol_lines} />
      <OutlinePanel symbols={sample.symbols} kinds={sample.symbol_kinds} lines={sample.symbol_lines} variant="rows" />
    </View>
  );
}
