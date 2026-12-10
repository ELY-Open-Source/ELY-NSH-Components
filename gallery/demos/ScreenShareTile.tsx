import { View } from "nsh";
import { ScreenShareTile } from "ely/social";
import { sample } from "../samples/social";

/** 1929 ScreenShareTile: a screen being shared: the screen in a monitor bezel with a live tag, who presents it, and stop and full-screen keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScreenShareTile name={sample.people[1]} src={sample.video} role={0} />
      <ScreenShareTile name={sample.me} src={sample.video} role={1} variant="bare" />
    </View>
  );
}
