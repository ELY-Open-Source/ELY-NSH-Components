import { View } from "nsh";
import { PackStation } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0730 PackStation: a packing bench: the order's items ticked into the box, the box size suggested on a segment, the scale's weight on a lit readout and the label printed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PackStation items={sample.skus} suggested={1} weight={2.43} />
      <PackStation items={sample.skus} suggested={2} weight={7.1} loading={true} variant="reflective" />
    </View>
  );
}
