import { View } from "nsh";
import { AnnouncementComposer } from "ely/education";
import { sample } from "../samples/education";

/** 0999 AnnouncementComposer: a notice to classes: the headline, the text in a rich editor, which classes see it, when it goes out, whether it stays pinned, and keys to post now or schedule. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnnouncementComposer classes={sample.class_list} />
      <AnnouncementComposer classes={sample.class_list} variant="floating" />
    </View>
  );
}
