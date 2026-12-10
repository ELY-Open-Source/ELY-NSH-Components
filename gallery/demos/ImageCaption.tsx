import { View } from "nsh";
import { ImageCaption } from "ely/media";
import { sample } from "../samples/media";

/** 1961 ImageCaption: a story's picture with its figure number, what it shows and who took it; a press opens it large. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImageCaption src={sample.photo} caption={sample.photo_caption} credit={sample.credit} figure="1" />
      <ImageCaption src={sample.photo} caption={sample.photo_caption} credit={sample.credit} figure="2" variant="bleed" />
    </View>
  );
}
