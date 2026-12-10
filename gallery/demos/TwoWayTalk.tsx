import { View } from "nsh";
import { TwoWayTalk } from "ely/home";

/** 1544 TwoWayTalk: talking through a camera: its live picture, and keys to mute, turn the picture off and hang up. */
export function Demo() {
  return (
    <View class="gap-6">
      <TwoWayTalk src="asset:/gallery/assets/scope.mp4" name="Front door" />
      <TwoWayTalk src="asset:/gallery/assets/scope.mp4" name="Gate" variant="floating" />
    </View>
  );
}
