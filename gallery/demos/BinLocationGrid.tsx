import { View } from "nsh";
import { BinLocationGrid } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0723 BinLocationGrid: the bins of one aisle as a grid of keys, the aisle chosen on a strip; a bin pressed latches and shows what it holds. */
export function Demo() {
  return (
    <View class="gap-6">
      <BinLocationGrid aisles={sample.aisle_codes} bins={sample.bins} contents={sample.bin_contents} />
      <BinLocationGrid aisles={sample.aisle_codes} bins={sample.bins} contents={sample.bin_contents} variant="accent" />
    </View>
  );
}
