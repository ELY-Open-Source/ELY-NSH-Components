import { View } from "nsh";
import { DigitalTwinView } from "ely/industry";
import { sample } from "../samples/industry";

/** 2195 DigitalTwinView: an asset's digital twin: its model picture, the layers to show over it, and its live tags with their values. */
export function Demo() {
  return (
    <View class="gap-6">
      <DigitalTwinView name="Press 4" src="asset:/gallery/assets/panel.png" tags={sample.twin_tags} values={sample.twin_values} />
      <DigitalTwinView name="Kiln 2" src="asset:/gallery/assets/panel.png" tags={sample.twin_tags} values={sample.twin_values} variant="plate" />
    </View>
  );
}
