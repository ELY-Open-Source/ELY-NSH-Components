import { View } from "nsh";
import { LikeDislike } from "ely/media";

/** 1985 LikeDislike: liking or disliking a video: two keys that fill when chosen, each with its count, and a bar of the share of likes. */
export function Demo() {
  return (
    <View class="gap-6">
      <LikeDislike likes={4210} dislikes={96} />
      <LikeDislike likes={4210} dislikes={96} choice={1} variant="accent" />
    </View>
  );
}
