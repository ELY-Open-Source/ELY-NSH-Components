import { View } from "nsh";
import { PublicNotice } from "ely/gov";
import { sample } from "../samples/gov";

/** 2521 PublicNotice: public notices open for comment: the notices, the chosen notice's text, the time left to comment, and a box to send an objection. */
export function Demo() {
  return (
    <View class="gap-6">
      <PublicNotice titles={sample.notices} bodies={sample.notice_bodies} dates={sample.notice_posted} deadlines={[1766102400000, 1766534400000, 1767052800000]} />
      <PublicNotice titles={sample.notices} bodies={sample.notice_bodies} dates={sample.notice_posted} deadlines={[1766102400000, 1766534400000, 1767052800000]} variant="inline" />
    </View>
  );
}
