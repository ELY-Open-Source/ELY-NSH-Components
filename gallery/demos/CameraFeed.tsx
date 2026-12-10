import { View } from "nsh";
import { CameraFeed } from "ely/home";

/** 1539 CameraFeed: one camera live: the picture with its name and time, a recording dot, and a key to take a snapshot. */
export function Demo() {
  return (
    <View class="gap-6">
      <CameraFeed src="asset:/gallery/assets/scope.mp4" name="Driveway" />
      <CameraFeed src="asset:/gallery/assets/scope.mp4" name="Back garden" variant="bare" />
    </View>
  );
}
