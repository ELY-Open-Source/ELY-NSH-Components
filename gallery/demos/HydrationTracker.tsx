import { View } from "nsh";
import { HydrationTracker } from "ely/medical";

/** 0920 HydrationTracker: water drunk today: a bar of lamps filling toward the goal, the total in millilitres, and keys to add a glass or bottle. */
export function Demo() {
  return (
    <View class="gap-6">
      <HydrationTracker drunk={1250} goal={2000} sizes={[250, 500]} />
      <HydrationTracker drunk={1750} goal={2000} sizes={[250, 500]} variant="dot" />
    </View>
  );
}
