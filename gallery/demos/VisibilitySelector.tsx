import { View } from "nsh";
import { VisibilitySelector } from "ely/media";
import { sample } from "../samples/media";

/** 2019 VisibilitySelector: who can see a video: public, unlisted, members or private as cards with what each means, and for members the tier needed. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisibilitySelector tiers={sample.tiers} />
      <VisibilitySelector tiers={sample.tiers} value={2} variant="list" />
    </View>
  );
}
