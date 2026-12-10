import { View } from "nsh";
import { VisualSearchEntry } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0620 VisualSearchEntry: search by a photo: a key opens a full-screen camera to frame the thing, or an upload for a picture already taken. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisualSearchEntry src={sample.camera} />
      <VisualSearchEntry src={sample.camera} variant="ink" size="large" />
    </View>
  );
}
