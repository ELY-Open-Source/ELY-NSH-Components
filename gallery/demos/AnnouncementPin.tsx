import { View } from "nsh";
import { AnnouncementPin } from "ely/social";
import { sample } from "../samples/social";

/** 1914 AnnouncementPin: an announcement pinned over a group: who pinned it and when, the notice on its banner, a key to read it in full and one to dismiss it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnnouncementPin message={sample.announcement} author={sample.people[2]} time="Mon" />
      <AnnouncementPin message={sample.announcement} author={sample.people[0]} time="2 h" variant="warning" />
    </View>
  );
}
