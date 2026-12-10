import { View } from "nsh";
import { CameraFlip } from "ely/social";
import { sample } from "../samples/social";

/** 1926 CameraFlip: the key that turns the camera round: the preview at its ratio, which camera is in use, and the turn key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CameraFlip src={sample.photo} facing={0} />
      <CameraFlip src={sample.photo} facing={1} variant="plain" />
    </View>
  );
}
