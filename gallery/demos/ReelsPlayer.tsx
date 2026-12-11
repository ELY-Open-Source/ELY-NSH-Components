import { View } from "nsh";
import { ReelsPlayer } from "ely/social";
import { sample } from "../samples/social";

/** 1874 ReelsPlayer: a short upright video: the player, a row of like, comment and share keys with counts under it, the author, the caption and the sound it uses. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReelsPlayer src={sample.video} author={sample.people[1]} caption={sample.video_caption} sound={sample.sound} counts={[4200, 318, 96]} />
      <ReelsPlayer src={sample.video} author={sample.people[2]} caption={sample.video_caption} sound={sample.sound} counts={[12, 0, 1]} variant="theater" />
    </View>
  );
}
