import { View } from "nsh";
import { VideoToggle } from "ely/social";
import { sample } from "../samples/social";

/** 1925 VideoToggle: the camera key beside your own picture: the camera crossed out when off and the preview stood down to a paused tag. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoToggle checked={true} src={sample.video} />
      <VideoToggle checked={false} src={sample.video} variant="bare" />
    </View>
  );
}
