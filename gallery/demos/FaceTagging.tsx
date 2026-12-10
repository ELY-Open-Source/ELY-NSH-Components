import { View } from "nsh";
import { FaceTagging } from "ely/video";
import { sample } from "../samples/video";

/** 1431 FaceTagging: people found in a clip: the frame, chips for the people to tag in it, and a field to add a new name. */
export function Demo() {
  return (
    <View class="gap-6">
      <FaceTagging frame={sample.still} people={sample.people} tagged={sample.tagged} />
      <FaceTagging frame={sample.still} people={sample.people} tagged={sample.tagged} variant="accent" />
    </View>
  );
}
