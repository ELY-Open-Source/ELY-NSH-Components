import { View } from "nsh";
import { MediaPost } from "ely/social";
import { sample } from "../samples/social";

/** 1864 MediaPost: a post of photos: the author line, the photos in a carousel that snaps slide by slide with a counter, and the words under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaPost author={sample.people[1]} time="1 d" images={sample.photos} captions={sample.photo_captions} text={sample.post_text} />
      <MediaPost author={sample.people[2]} time="3 d" images={sample.photos} captions={sample.photo_captions} text={sample.post_text} variant="peek" />
    </View>
  );
}
