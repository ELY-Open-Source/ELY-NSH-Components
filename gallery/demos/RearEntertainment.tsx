import { View } from "nsh";
import { RearEntertainment } from "ely/car";
import { sample } from "../samples/car";

/** 1661 RearEntertainment: the rear screens: shows to swipe through, the rear volume, and a key to play the one shown in the back. */
export function Demo() {
  return (
    <View class="gap-6">
      <RearEntertainment images={sample.show_images} titles={sample.show_titles} volume={0.5} />
      <RearEntertainment images={sample.show_images} titles={sample.show_titles} volume={0.2} variant="peek" />
    </View>
  );
}
