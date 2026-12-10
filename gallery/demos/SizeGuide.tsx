import { View } from "nsh";
import { SizeGuide } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0594 SizeGuide: a size chart behind a key: a sheet with each size's measurements in a table, switched between centimetres and inches in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <SizeGuide sizes={sample.sizes} measures={sample.measures} values={sample.measure_values} />
      <SizeGuide sizes={sample.sizes} measures={sample.measures} values={sample.measure_values} variant="striped" />
    </View>
  );
}
