import { View } from "nsh";
import { SolarFarmLayout } from "ely/energy";
import { sample } from "../samples/energy";

/** 2318 SolarFarmLayout: the solar farm by block: each block as a tile with its output, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <SolarFarmLayout blocks={sample.blocks} outputs={sample.block_outputs} />
      <SolarFarmLayout blocks={sample.blocks} outputs={sample.block_outputs} variant="masonry" />
    </View>
  );
}
