import { View } from "nsh";
import { SkipIntro } from "ely/media";

/** 1991 SkipIntro: the skip key shown while the opening titles run: the key, and a bar draining as the titles near their end. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkipIntro at={12} start={5} end={70} />
      <SkipIntro at={50} start={5} end={70} variant="outline" />
    </View>
  );
}
