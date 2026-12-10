import { View } from "nsh";
import { CameraGrid } from "ely/home";
import { sample } from "../samples/home";

/** 1540 CameraGrid: all cameras in one grid, the one that saw motion last lit, any of them pinned large. */
export function Demo() {
  return (
    <View class="gap-6">
      <CameraGrid names={sample.cameras} sources={sample.camera_sources} active={1} />
      <CameraGrid names={sample.cameras} sources={sample.camera_sources} active={0} variant="spotlight" />
    </View>
  );
}
