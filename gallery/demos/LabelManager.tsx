import { View } from "nsh";
import { LabelManager } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1174 LabelManager: a repository's labels: the labels as chips with remove keys, a field to add one, the swatch it will wear, and a line on how labels are used. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabelManager names={sample.label_names} />
      <LabelManager names={sample.label_names} variant="ink" />
    </View>
  );
}
