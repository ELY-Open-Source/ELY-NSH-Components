import { View } from "nsh";
import { LandUseLayer } from "ely/gov";
import { sample } from "../samples/gov";

/** 2446 LandUseLayer: the land use layer: the uses to show as chips, the shown uses as tiles sized by area, and the shown total. */
export function Demo() {
  return (
    <View class="gap-6">
      <LandUseLayer uses={sample.land_uses} areas={[4200, 1850, 960, 1300, 2400]} />
      <LandUseLayer uses={sample.land_uses} areas={[4200, 1850, 960, 1300, 2400]} variant="outline" />
    </View>
  );
}
