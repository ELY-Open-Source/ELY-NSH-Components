import { View } from "nsh";
import { CastButton } from "ely/media";
import { sample } from "../samples/media";

/** 1994 CastButton: sending a video to a screen: a cast key that opens the screens nearby, the one in use marked with a live dot, and a stop key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CastButton devices={sample.screens} kinds={sample.screen_kinds} />
      <CastButton devices={sample.screens} kinds={sample.screen_kinds} connected={1} variant="ink" />
    </View>
  );
}
