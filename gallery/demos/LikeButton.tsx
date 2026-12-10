import { View } from "nsh";
import { LikeButton } from "ely/social";

/** 1870 LikeButton: a like key: a chip that lights when pressed, beside a count in digit cells that rolls one on or off. */
export function Demo() {
  return (
    <View class="gap-6">
      <LikeButton count={41} pressed={false} />
      <LikeButton count={1208} pressed={true} variant="ink" size="large" />
    </View>
  );
}
