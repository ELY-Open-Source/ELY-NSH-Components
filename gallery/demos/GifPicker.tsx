import { View } from "nsh";
import { GifPicker } from "ely/social";
import { sample } from "../samples/social";

/** 1859 GifPicker: moving pictures found by a search: trending terms as chips, the results in a masonry of cards, and a credit line for the source. */
export function Demo() {
  return (
    <View class="gap-6">
      <GifPicker terms={sample.gif_terms} results={sample.gif_results} source={sample.gif_source} />
      <GifPicker terms={sample.gif_terms} results={sample.gif_results} source={sample.gif_source} variant="grid" />
    </View>
  );
}
