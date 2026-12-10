import { View } from "nsh";
import { PhotoProofCapture } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0784 PhotoProofCapture: photos as proof of delivery: the camera, the shots taken so far in a strip that opens each, and a key to send them once there is one. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoProofCapture src={sample.camera} photos={sample.photos.slice(1, 3)} />
      <PhotoProofCapture src={sample.camera} photos={sample.photos.slice(1, 4)} variant="grid" />
    </View>
  );
}
