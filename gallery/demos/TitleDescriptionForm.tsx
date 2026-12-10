import { View } from "nsh";
import { TitleDescriptionForm } from "ely/media";
import { sample } from "../samples/media";

/** 2016 TitleDescriptionForm: a video's title and description: a title field with its count, a growing description, a list of what is still missing, and save. */
export function Demo() {
  return (
    <View class="gap-6">
      <TitleDescriptionForm title={sample.video_title} description={sample.description} max={100} />
      <TitleDescriptionForm max={100} variant="bare" />
    </View>
  );
}
