import { View } from "nsh";
import { ColorLabels } from "ely/video";
import { sample } from "../samples/video";

/** 1434 ColorLabels: a clip's color label: the swatches with their meaning, the label chosen, and a chip to show only clips with it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ColorLabels names={sample.label_names} chosen={1} />
      <ColorLabels names={sample.label_names} chosen={4} variant="strip" />
    </View>
  );
}
