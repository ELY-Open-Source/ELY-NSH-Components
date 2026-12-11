import { View } from "nsh";
import { CctvWall } from "ely/gov";
import { sample } from "../samples/gov";

/** 2441 CctvWall: the camera wall: the layout of 4, 9 or 16 tiles, and the camera feeds in a grid with one pinned large. */
export function Demo() {
  return (
    <View class="gap-6">
      <CctvWall cameras={sample.cameras} sources={sample.camera_sources} focus={0} />
      <CctvWall cameras={sample.cameras} sources={sample.camera_sources} focus={2} variant="spotlight" />
    </View>
  );
}
