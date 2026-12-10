import { View } from "nsh";
import { CropTransform } from "ely/video";
import { sample } from "../samples/video";

/** 1424 CropTransform: the crop and scale of a clip: a frame to drag over the picture with aspect choices, and the scale to drag. */
export function Demo() {
  return (
    <View class="gap-6">
      <CropTransform src={sample.still} crop={[0.05, 0.1, 0.9, 0.8]} scale={110} />
      <CropTransform src={sample.still} crop={[0, 0, 1, 1]} scale={100} variant="plain" />
    </View>
  );
}
