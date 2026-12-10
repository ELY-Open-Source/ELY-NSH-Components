import { View } from "nsh";
import { MediaKit } from "ely/media";
import { sample } from "../samples/media";

/** 2032 MediaKit: a creator's press kit: the audience numbers in a strip, the rates by format, the logo files to download, and a code linking to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaKit figures={sample.kit_figures} formats={sample.kit_formats} rates={sample.kit_rates} link={sample.kit_link} />
      <MediaKit figures={sample.kit_figures} formats={sample.kit_formats} rates={sample.kit_rates} link={sample.kit_link} variant="ink" />
    </View>
  );
}
